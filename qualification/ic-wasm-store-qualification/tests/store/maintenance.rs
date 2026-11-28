use super::{CanisterId, Client, frame, store, support};
use ic_testkit::pocket_ic::ErrorCode;

#[tokio::test(flavor = "current_thread")]
async fn closed_upgrade_preserves_removal_fences_and_exact_activation_owner() {
    let wasm = support::wasm();
    let owner = support::instance().await;
    let pic = &owner;
    let operator = CanisterId::self_authenticating(b"closed upgrade owner");
    let other = CanisterId::self_authenticating(b"other authorized controller");
    let id = pic
        .create_canister_with_settings(Some(operator), None)
        .await;
    pic.install_canister(id, wasm, vec![], Some(operator)).await;
    pic.set_controllers(id, Some(operator), vec![operator, other])
        .await
        .unwrap();
    let balance = pic.cycle_balance(id).await;
    for (caller, method, bytes) in [
        (CanisterId::anonymous(), "prepare", vec![]),
        (CanisterId::anonymous(), "put", vec![]),
        (operator, "observe", vec![0; store::LIMITS.bytes + 1]),
    ] {
        let refusal = pic
            .submit_call(id, caller, method, bytes)
            .await
            .unwrap_err();
        assert_eq!(refusal.error_code, ErrorCode::CanisterRejectedMessage);
    }
    assert_eq!(pic.cycle_balance(id).await, balance);
    let client = Client { pic, id, operator };
    let mut manifests = Vec::new();
    for index in 0..3 {
        let header = b"\0asm\x01\0\0\0";
        let mut bytes = header.to_vec();
        bytes.extend(vec![0; index]);
        let manifest = store::Manifest {
            release: store::Release {
                name: "closed-upgrade".into(),
                version: index.to_string(),
            },
            // The cancelled layout claims the published digest. Its tombstone must
            // keep its own geometry throughout preservation and controller recovery.
            hash: if index == 2 {
                store::digest(header)
            } else {
                store::digest(&bytes)
            },
            bytes: bytes.len() as u64,
            chunks: vec![store::digest(&bytes)],
        };
        let result: Result<store::Status, store::Error> = client
            .update("prepare", store::PREPARE, &manifest, store::LIMITS)
            .await;
        result.unwrap();
        if index == 0 {
            let result: Result<store::Status, store::Error> = client
                .update(
                    "put",
                    store::PUT,
                    &store::Put {
                        release: manifest.release.clone(),
                        index: 0,
                        bytes,
                    },
                    store::CHUNK_LIMITS,
                )
                .await;
            result.unwrap();
            let result: Result<store::Status, store::Error> = client
                .update("publish", store::PUBLISH, &manifest.release, store::LIMITS)
                .await;
            result.unwrap();
        } else if index == 2 {
            let result: Result<store::Manifest, store::Error> = client
                .update(
                    "remove",
                    store::REMOVE,
                    &store::Remove::Cancel(manifest.clone()),
                    store::LIMITS,
                )
                .await;
            result.unwrap();
        }
        manifests.push(manifest);
    }
    let before = client.info().await;
    let attempt = store::MaintenanceAttempt {
        sequence: 1,
        operation: [6; 32],
    };
    // Exercise the installed guards for each removal endpoint. The valid
    // controller calls below distinguish rejected input from a broken endpoint.
    for (method, request) in [
        (
            "remove",
            frame(store::REMOVE, &store::Remove::Delete(manifests[0].clone())),
        ),
        (
            "remove",
            frame(store::REMOVE, &store::Remove::Cancel(manifests[1].clone())),
        ),
        (
            "observe",
            frame(store::OBSERVE, &store::Observe::Tombstones(None)),
        ),
    ] {
        assert!(
            pic.update_call(id, CanisterId::anonymous(), method, request)
                .await
                .is_err()
        );
        assert!(
            pic.update_call(id, operator, method, vec![0; store::LIMITS.bytes + 1])
                .await
                .is_err()
        );
    }
    for (action, manifest) in [
        (store::Remove::Delete as fn(_) -> _, &manifests[0]),
        (store::Remove::Cancel, &manifests[1]),
    ] {
        let request = action(manifest.clone());
        assert!(
            pic.update_call(id, operator, "remove", frame(store::OBSERVE, &request))
                .await
                .is_err()
        );
        let wrong_direction = super::encode_frame(
            &request,
            ic_wire::Encoding::Frame {
                method: store::REMOVE,
                direction: ic_wire::Direction::Response,
            },
            crate::wire_limits(store::LIMITS),
        )
        .unwrap();
        let refusal = pic
            .update_call(id, operator, "remove", wrong_direction)
            .await
            .unwrap_err();
        assert!(
            refusal
                .reject_message
                .contains("Guard(\"Store Wire request header:")
        );
        let mut conflicting = manifest.clone();
        conflicting.hash[0] ^= 1;
        let result: Result<store::Manifest, store::Error> = client
            .update("remove", store::REMOVE, &action(conflicting), store::LIMITS)
            .await;
        assert_eq!(result, Err(store::Error::Conflict));
    }
    assert_eq!(client.info().await, before);
    let closed: Result<Option<store::Admission>, store::Error> = client
        .update(
            "admission",
            store::ADMISSION,
            &store::AdmissionCommand::Close(attempt.clone()),
            store::LIMITS,
        )
        .await;
    let closed = closed.unwrap();
    let preserved = preservation_pages(&client, &attempt).await;
    assert_eq!(preserved.len(), 4); // Three labels and explicit end, not active count.
    assert_eq!(
        preserved[2].entry,
        Some(store::preservation::Entry::Removed(manifests[2].clone()))
    );
    let request = store::preservation::Request {
        attempt: attempt.clone(),
        after: None,
    };
    for caller in [CanisterId::anonymous(), other] {
        let reply = pic
            .update_call(
                id,
                caller,
                "observe_preservation",
                frame(store::PRESERVATION, &request),
            )
            .await;

        if caller == other {
            let decoded: Result<store::preservation::Page, store::Error> = super::decode_frame(
                &reply.unwrap(),
                ic_wire::Encoding::Frame {
                    method: store::PRESERVATION,
                    direction: ic_wire::Direction::Response,
                },
                crate::wire_limits(store::LIMITS),
            )
            .unwrap();
            assert_eq!(decoded, Err(store::Error::Conflict));
        } else {
            let refusal = reply.unwrap_err();
            assert_eq!(refusal.error_code, ErrorCode::CanisterRejectedMessage);
        }
    }
    let refusal = pic
        .update_call(id, operator, "observe_preservation", frame(113, &request))
        .await
        .unwrap_err();
    assert_eq!(refusal.error_code, ErrorCode::CanisterCalledTrap);
    assert!(
        refusal
            .reject_message
            .contains("Guard(\"Store Wire request header:")
    );
    let refusal = pic
        .update_call(id, operator, "observe_preservation", b"IW".to_vec())
        .await
        .unwrap_err();
    assert!(
        refusal
            .reject_message
            .contains("Guard(\"Store Wire request header is truncated")
    );
    assert_eq!(preservation_pages(&client, &attempt).await, preserved);
    let candidate = std::fs::read(std::env::var_os("IC_WASM_STORE_CANDIDATE").unwrap()).unwrap();
    pic.stop_canister(id, Some(operator)).await.unwrap();
    pic.upgrade_canister(id, candidate, vec![], Some(operator))
        .await
        .unwrap();
    pic.start_canister(id, Some(operator)).await.unwrap();
    let observed: Result<Option<store::Admission>, store::Error> = client
        .update(
            "admission",
            store::ADMISSION,
            &store::AdmissionCommand::Observe,
            store::LIMITS,
        )
        .await;
    assert_eq!(observed.unwrap(), closed);
    assert_eq!(preservation_pages(&client, &attempt).await, preserved);
    for command in [
        store::Remove::Delete(manifests[0].clone()),
        store::Remove::Cancel(manifests[1].clone()),
        store::Remove::Cancel(manifests[2].clone()),
    ] {
        let result: Result<store::Manifest, store::Error> = client
            .update("remove", store::REMOVE, &command, store::LIMITS)
            .await;
        assert_eq!(result, Err(store::Error::Closed));
    }
    let result: Result<store::Status, store::Error> = client
        .update("prepare", store::PREPARE, &manifests[2], store::LIMITS)
        .await;
    assert_eq!(result, Err(store::Error::Closed));
    assert!(!before.maintenance_candidate);
    assert_eq!(
        client.info().await,
        store::Info {
            maintenance_candidate: true,
            ..before
        }
    );
    assert!(client.status(&manifests[0].release).await.published);
    assert_eq!(client.status(&manifests[1].release).await.missing, vec![0]);
    let store::Observation::Tombstones(removed) = client
        .observe(&store::Observe::Tombstones(None))
        .await
        .unwrap()
    else {
        panic!("expected removed releases")
    };
    assert_eq!(removed, vec![manifests[2].clone()]);
    let alternate = Client {
        pic,
        id,
        operator: other,
    };
    let result: Result<Option<store::Admission>, store::Error> = alternate
        .update(
            "admission",
            store::ADMISSION,
            &store::AdmissionCommand::Activate(attempt.clone()),
            store::LIMITS,
        )
        .await;
    assert_eq!(result, Err(store::Error::Conflict));
    let observed: Result<Option<store::Admission>, store::Error> = client
        .update(
            "admission",
            store::ADMISSION,
            &store::AdmissionCommand::Observe,
            store::LIMITS,
        )
        .await;
    assert_eq!(observed.unwrap(), closed);
    pic.set_controllers(id, Some(operator), vec![other])
        .await
        .unwrap();
    let client = alternate;
    let stale = store::MaintenanceAttempt {
        sequence: attempt.sequence,
        operation: [99; 32],
    };
    let refused: Result<Option<store::Admission>, store::Error> = client
        .update(
            "admission",
            store::ADMISSION,
            &store::AdmissionCommand::Activate(stale),
            store::LIMITS,
        )
        .await;
    assert_eq!(refused, Err(store::Error::Conflict));
    let active: Result<Option<store::Admission>, store::Error> = client
        .update(
            "admission",
            store::ADMISSION,
            &store::AdmissionCommand::Activate(attempt),
            store::LIMITS,
        )
        .await;
    let active = active.unwrap().unwrap();
    assert!(!active.closed);
    assert_eq!(active.owner, operator.as_slice());
    assert_eq!(active.attempt, closed.unwrap().attempt);
    let deleted: Result<store::Manifest, store::Error> = client
        .update(
            "remove",
            store::REMOVE,
            &store::Remove::Delete(manifests[0].clone()),
            store::LIMITS,
        )
        .await;
    assert_eq!(deleted.unwrap(), manifests[0]);
    let cancelled: Result<store::Manifest, store::Error> = client
        .update(
            "remove",
            store::REMOVE,
            &store::Remove::Cancel(manifests[1].clone()),
            store::LIMITS,
        )
        .await;
    assert_eq!(cancelled.unwrap(), manifests[1]);
    let restored: Result<store::Status, store::Error> = client
        .update("prepare", store::PREPARE, &manifests[2], store::LIMITS)
        .await;
    assert_eq!(restored.unwrap().missing, vec![0]);
    assert_eq!(client.info().await.reserved_bytes, manifests[2].bytes);
    owner.drop().await;
}

async fn preservation_pages(
    client: &Client<'_>,
    attempt: &store::MaintenanceAttempt,
) -> Vec<store::preservation::Page> {
    let mut request = store::preservation::Request {
        attempt: attempt.clone(),
        after: None,
    };
    let mut pages: Vec<store::preservation::Page> = Vec::new();
    for _ in 0..4 {
        let page = client
            .update::<_, Result<store::preservation::Page, store::Error>>(
                "observe_preservation",
                store::PRESERVATION,
                &request,
                store::LIMITS,
            )
            .await
            .unwrap();
        if let Some(previous) = pages.last() {
            assert_eq!(page.catalog, previous.catalog);
            if let Some(entry) = &page.entry {
                assert!(previous.entry.as_ref().unwrap().order_key() < entry.order_key());
            }
        }
        request.after = page
            .entry
            .as_ref()
            .map(|entry| entry.manifest().release.clone());
        pages.push(page);
        if request.after.is_none() {
            return pages;
        }
    }
    panic!("missing preservation end page");
}
