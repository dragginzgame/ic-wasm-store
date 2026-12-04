# IC Wasm Store

A controller-authorized Internet Computer canister for immutable Wasm releases.
Store supports resumable uploads, shared chunks, quotas, operation pins, and
management-cache preparation. The consuming application owns installation and
fleet orchestration.

**Moving from Store 0.14 or earlier requires fresh backing.** Keep the old
canister while you republish trusted artifacts and reconcile pins, callers, and
maintenance obligations. Reinstalling on the same canister erases its state.
[Storage format and cutover](docs/design/extraction.md#stable-storage)

## Packages

| Package | Use |
| --- | --- |
| [ic-wasm-store](crates/ic-wasm-store/README.md) | Standalone canister for `wasm32-unknown-unknown` |
| [ic-wasm-store-protocol](crates/ic-wasm-store-protocol/README.md) | Request and reply types, method IDs, and frame budgets |

## Operations

A controller prepares an exact manifest, uploads missing chunks, then
publishes. Publication verifies chunk hashes, the complete digest, and the
raw Wasm header. Full module validation and installation approval belong to the
consumer. Artifacts are limited to 8 MiB in 1 MiB chunks. Default quotas are
128 MiB of reserved payload and 1,024 labels, with ceilings of 256 MiB and
4,096 labels.

External update ingress inspection checks the method, caller, and request size
before induction. Entry guards check the applicable controller policy, size,
and fixed Wire header before Runtime copies the payload. The granted-read
handler checks the exact grant and current issuer authority. Inspection
refusal returns IC reject code 4. Entry guard refusal traps with code 5.
[Read grants](crates/ic-wasm-store-protocol/README.md#read-grants)

For integrity-sensitive reads, obtain the published manifest through replicated
`observe(Status)`. Verify each chunk hash and the assembled length and digest.
Use replicated observations when decisions depend on current Store state.
The `inspect` and `read` queries are uncertified.

Pins survive controller rotation and keep all aliases of the artifact retained.
Removal leaves a tombstone that permanently reserves the label. Restore it
through `prepare` with the exact manifest.
[Removal and restoration](docs/design/extraction.md#removal-and-restoration)

`prepare_cache` adds missing chunks to the management chunk store. Cache
readiness is an observation. Removing a release leaves cached copies in
place. Coordinate pending installs before calling `clear_chunk_store`, then
prepare any needed pinned artifacts again.

For a compatible in-place upgrade, close maintenance admission and settle
outstanding work. Stop the canister, wait for `Stopped`, upgrade, and restart
it. Controllers can recover an orphaned closure with the exact retained
attempt.
[Maintenance and preservation](docs/design/extraction.md#maintenance-and-preservation)

## Development

Install Git, rustup, and GNU Make. The managed development tools support Linux
x86-64 and ARM64 and Apple silicon. Managed PocketIC setup supports Linux
x86-64 and Apple silicon.

```sh
rustup toolchain install 1.100.0 --profile minimal --component rustfmt,clippy --target wasm32-unknown-unknown
make install-tools
make tools-check
make install-hooks
```

| Command | Scope |
| --- | --- |
| `make test` | Native protocol and Store tests |
| `make clippy` | Native, Wasm, and qualification lint checks |
| `make doc` | Rustdoc for both workspaces |
| `make build` | Standalone Store Wasm |
| `make qualification-setup` | Prepare the reviewed PocketIC bundle |
| `make qualification-test` | Build the Store and two qualification variants and run the installed suite |
| `make test-tooling` | Tooling integration fixtures |
| `make release-verify` | Formatting, tooling admission, lints, native tests, docs, and the installed suite |
| `make ci` | Release verification, Wire baseline, and tooling fixtures |

Run `make qualification-setup` before the installed tests or `make ci` on a
fresh checkout. See the [qualification guide](qualification/README.md) for
test filters and external simulator setup.

### Wire API baseline

The baseline compares the mounted Wire schemas and method identities with
`api/wire` and verifies the canister export names and call modes against the
release Wasm. For a focused check:

```sh
make build
make check-wire-api WIRE_API_WASM=target/wasm32-unknown-unknown/release/ic_wasm_store.wasm
```

Review the generated manifests before updating the baseline for a deliberate
contract change. Check representative client frames when the encoding changes.

## Publication

For authorized package delivery from prepared, committed, and pushed source,
run `make publish`. It owns qualification and publishes both product crates.
The [delivery guide](docs/operations/delivery.md) covers archive verification,
evidence reuse, hosted CI, and partial-upload recovery.
