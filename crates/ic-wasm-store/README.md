# IC Wasm Store

A standalone Internet Computer canister for immutable, controller-authorized
Wasm custody. Store retains resumable uploads, shared chunks, quotas and pins,
and prepares the management chunk cache. Consumers use
[ic-wasm-store-protocol](https://crates.io/crates/ic-wasm-store-protocol) to call it.

## Build

From the repository root at the release tag you intend to deploy, run:

```sh
rustup toolchain install 1.100.0 --profile minimal --component rustfmt,clippy --target wasm32-unknown-unknown
make build
```

The build writes `target/wasm32-unknown-unknown/release/ic_wasm_store.wasm`.
Use the default feature selection for deployment. The `maintenance-candidate`
and `incompatible-settings-fixture` features are for qualification.

Check the stable record format before upgrading an existing canister.
[Store design and compatibility](https://github.com/dragginzgame/ic-wasm-store/blob/main/docs/design/extraction.md#stable-storage)

[Development and operations](https://github.com/dragginzgame/ic-wasm-store#readme) ·
[Qualification](https://github.com/dragginzgame/ic-wasm-store/tree/main/qualification)
