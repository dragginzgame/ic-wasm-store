# Store design and compatibility

Store owns Wasm custody, verification, retention, cache preparation, and
maintenance admission. Canic owns Root orchestration and fleet qualification.
Platform supplies the management codecs and IC runtime. Storage owns the checked
stable-memory allocations. [Original extraction source](https://github.com/dragginzgame/canic/tree/c39aee1e34dae82be6da89bf6242c3a0e22ade84)

## Stable storage

Store reopens the four named allocations under `store.*.v1`. A load failure
traps during upgrade. Artifact and settings records use Postcard payloads
tagged `WSA1` and `WSS1`, respectively. In-place upgrades require a source
Store from version 0.15 onward with compatible records. Each reader requires
its exact tag.
If the stored format is incompatible, install a fresh Store on a separate
canister. Keep the source canister while you republish trusted artifacts and
reconcile pins, callers, and maintenance obligations. Reinstalling on the
source canister erases its state.

An artifact key hashes the domain `Store artifact geometry v1`, the claimed
32-byte content digest, the eight-byte big-endian length, and the ordered
32-byte chunk digests. Exact aliases share progress, pins, and payload
reservation. Distinct layouts get independent reservations even when they
claim the same content digest. Publication verifies the actual digest.

## Removal and restoration

Call `remove(Delete(manifest))` for a published release or
`remove(Cancel(manifest))` for an unpublished release. An exact tombstone
replay succeeds with either operation while admission is open. Identity or
phase mismatches and retained pins return `Conflict`. Missing labels return
`NotFound`. Closed admission returns `Closed`.

Removing the last active alias releases the artifact reservation and reclaims
chunks unused by other active artifacts, including incomplete uploads.
Reclaimed space can be reused within stable memory.

Tombstones retain the exact manifest and continue to count against label quota.
Use `prepare` to restore the same manifest. Restoration rechecks payload quota.
Upload any missing chunks and publish again unless an active alias keeps the
artifact published. Settle outstanding removal calls first. A delayed exact
removal can affect the restored label.

Use replicated `observe(Tombstones)` to list removed manifests. Pass the
returned release as the exclusive cursor. `inspect(Status)` and
`inspect(List)` report active releases. `Info.releases` includes tombstones,
and `Info.artifacts` includes layouts retained only for tombstones.

## Maintenance and preservation

Close admission to fence new mutations. Outstanding calls still need to settle.
The captured controller can page through `observe_preservation` using the
exact closed attempt. Each page includes counters and one active or removed
entry, with an explicit end page. Use `Entry::order_key` and the returned
release as the next exclusive cursor. Include the entry discriminator when
committing to a preservation scan.

If the owner is removed from the controller set, a remaining controller can
activate the exact closed attempt. Activation retains its owner and sequence.
Closing invalidates read grants. A caller must obtain a new grant after reopen.
