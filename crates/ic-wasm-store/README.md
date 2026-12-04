# IC Wasm Store

A standalone Internet Computer canister for immutable, controller-authorized
Wasm custody. Store retains resumable uploads, shared chunks, quotas and pins,
and prepares the management chunk cache. Consumers use
[ic-wasm-store-protocol](https://crates.io/crates/ic-wasm-store-protocol) to call it.

## Build

Build the tagged source with its committed lockfile:

```sh
git clone --branch v0.15.5 https://github.com/dragginzgame/ic-wasm-store.git
cd ic-wasm-store
rustup toolchain install 1.100.0 --profile minimal --component rustfmt,clippy --target wasm32-unknown-unknown
make build
```

The build writes `target/wasm32-unknown-unknown/release/ic_wasm_store.wasm`.
Use the default feature selection for deployment. The `maintenance-candidate`
and `incompatible-settings-fixture` features are for qualification.

Moving from Store 0.14 or earlier requires fresh backing. Keep the old canister
while republishing trusted bytes and reconciling pins and maintenance obligations.
[Store design and compatibility](https://github.com/dragginzgame/ic-wasm-store/blob/main/docs/design/extraction.md#stable-storage)

[Development and operations](https://github.com/dragginzgame/ic-wasm-store#readme) ·
[Qualification](https://github.com/dragginzgame/ic-wasm-store/tree/main/qualification)
