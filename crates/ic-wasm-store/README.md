# IC Wasm Store

A standalone Internet Computer canister for immutable, versioned Wasm artifacts.
It provides controller-authorized resumable uploads, shared chunks, integrity
verification, quotas, retained operation pins and management-cache preparation.
It stores and prepares code; the consuming application owns deployment approvals
and installation.

This package supplies the canister implementation. For request/response types in
native clients or other canisters, use
[ic-wasm-store-protocol](https://crates.io/crates/ic-wasm-store-protocol).
The native library exposes no Store service API. IC entrypoints are exported
on `wasm32-unknown-unknown`.

## Build

With Git, rustup and GNU Make installed, use the tagged source and its committed
lockfile for a reproducible dependency selection:

```sh
git clone --branch v0.15.1 https://github.com/dragginzgame/ic-wasm-store.git
cd ic-wasm-store
rustup toolchain install 1.100.0 --profile minimal --component rustfmt,clippy --target wasm32-unknown-unknown
make build
```

The build produces `target/wasm32-unknown-unknown/release/ic_wasm_store.wasm`.
It does not install or upgrade a canister. The `maintenance-candidate` feature
is for qualification only; do not enable it for live deployment.

## Contract

Store 0.15 requires fresh backing. When switching to 0.15, retain the old canister
while republishing trusted bytes and reconciling pins and maintenance obligations.
Pins survive controller removal. Query reads are uncertified; verify chunk hashes
against a replicated published manifest. Coordinate management chunk-store
clearing with outstanding installations.

Release names and versions bind permanently to exact content. Controllers can
delete published releases or cancel unpublished uploads, then restore the same
manifest. Different bytes require a new version. Pinned artifacts cannot be
removed. Unshared payloads are reclaimed, while tombstones continue consuming
release-label quota. Removal does not shrink stable memory or clear management
cache copies.

Restoration replaces the tombstone with an active release and rechecks payload
quota. Missing bytes must be uploaded and publication repeated unless an active
alias already retains the published artifact. Queries through `inspect(Status)` and `inspect(List)` expose
active releases. Use `observe(Tombstones)` to list removed identities.

Artifacts are limited to 8 MiB in 1 MiB chunks. Publication verifies hashes and
the raw Wasm header, not full module validity. Only `read_granted` accepts
non-controller callers, and only with an active read grant for that caller.
Closing maintenance admission does not drain outstanding calls. Consumers must
settle outstanding removal requests before restoring a label, and executables
predating tombstones cannot reopen state after tombstones are written.

Closed maintenance scans can use `observe_preservation` (Wire 117) to retain
explicit active/removed identities and compare the protocol's exact entry order.
Method 113 is retired. Finish outstanding maintenance using its original executable before switching.

Before upgrading, stop the canister and wait for `Stopped`, then upgrade and
restart it. Init and post-upgrade arguments are limited to 16 KiB. Ingress inspection refuses unauthorized or oversized requests before induction
(IC reject code 4). The handler independently checks authorization and frame limits.

This is experimental software requiring Rust 1.100.0. Hosted CI targets Linux
and macOS, including final cache-callback fencing. Registry publication
does not qualify consumer orchestration or live deployment.

- [Protocol API](https://docs.rs/ic-wasm-store-protocol)
- [Source and development instructions](https://github.com/dragginzgame/ic-wasm-store)
- [Compatibility and removal semantics](https://github.com/dragginzgame/ic-wasm-store/blob/v0.15.1/docs/design/extraction.md)
- [Qualification coverage](https://github.com/dragginzgame/ic-wasm-store/blob/v0.15.1/qualification/README.md)
