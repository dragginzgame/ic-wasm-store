# Changelog

## [0.15.6] - 2026-12-05

### 🧪 Testing

- Exercise unknown record tags with synthetic bytes while retaining cross-kind and incompatible-settings checks. [#15](https://github.com/dragginzgame/ic-wasm-store/issues/15)

### 🔧 Tooling

- Adopt Toko Tooling 0.48.3 in the product and qualification workspaces. The line-count launcher is now `tcloc`.

### 📦 Dependencies

- The product lockfile selects IC Storage 0.80.11 and IC Wire 0.34.9.

## [0.15.5] - 2026-12-04

### 🔧 Tooling

- Adopt Toko Tooling 0.47.7.

### 📦 Dependencies

- The product lockfile selects IC Storage 0.80.10.

### 📚 Documentation

- Consolidate current Store, qualification, and release instructions and remove superseded workflows.

## [0.15.4] - 2026-12-03

### 📦 Dependencies

- Adopt Toko Tooling 0.47.5. The release lockfiles select IC Wire 0.34.8, IC Storage 0.80.9, and Testkit 0.111.1 for the qualification client.

## [0.15.3] - 2026-12-02

### 📦 Dependencies

- Adopt Toko Tooling 0.47.3. The release lockfiles select IC Wire 0.34.5 and IC Storage 0.80.7.

### 🧪 Testing

- Move the release Wasm and Wire manifest checks into the canister test module and update the exact test selector. [#14 — Place the Wire API qualification module under the canister tests](https://github.com/dragginzgame/ic-wasm-store/issues/14)

## [0.15.2] - 2026-12-01

### 📦 Dependencies

- Adopt IC Wire 0.34.3, Platform Runtime 0.23.31, Platform Protocol 0.3.12, and Toko Tooling 0.47.1.

### 🧪 Testing

- Exercise upgrade refusal and rollback with a local Store fixture that writes an incompatible settings tag. The installed suite verifies that the rolled-back Store can still publish the retained upload. [#13 — Replace the 0.14.0 release fixture and trim retired record-tag cases](https://github.com/dragginzgame/ic-wasm-store/issues/13)

## [0.15.1] - 2026-11-30

### 📦 Dependencies

- Use IC Wire 0.34.2 in the product and qualification workspaces.

### 🧪 Testing

- Use Testkit 0.111.0 for the installed qualification client and PocketIC launcher. Managed simulator setup runs on Linux x86-64 and Apple silicon.

## [0.15.0] - 2026-11-30

### ⚠️ Breaking

- Install on fresh backing. Artifact records use the `WSA1` tag and settings use `WSS1`. Stores through 0.14 cannot upgrade in place. [#12 — Hard-cut artifact and settings records to fresh v1 formats](https://github.com/dragginzgame/ic-wasm-store/issues/12)

### 📦 Dependencies

- Adopt IC Wire 0.34.1, Platform Runtime 0.23.29, and Toko Tooling 0.47.0.

## [0.14.0] - 2026-11-28

### ⚠️ Breaking

- Update to IC Wire 0.34.0. Rust clients using the protocol's `wire-codec` feature should use Wire 0.34 for the matching codec traits.

### 🔧 Changed

- Validate request headers before copying payloads and share the reply encoder across endpoints. The generated Wire contracts and encoded frames are preserved.

## [0.13.0] - 2026-11-28

### ⚠️ Breaking

- Adopt IC Wire 0.33.1. All Store requests and replies use the sparse `ic_wire::Message<T>` envelope. Upgrade clients and the canister together. Method IDs and frame size limits are preserved. Codec allocation allowances account for the new projection and encoding passes.
- The protocol exports numeric `FrameBudget` values for `LIMITS` and `CHUNK_LIMITS`. Copy their four fields into the client codec’s limits. Passive consumers can use the protocol without IC Wire.

## [0.12.0] - 2026-11-28

### ⚠️ Breaking

- Adopt IC Wire 0.32.0. Rust clients that pass the protocol’s `LIMITS` or `CHUNK_LIMITS` to IC Wire should update to the 0.32 line.

## [0.11.0] - 2026-11-26

### ⚠️ Breaking

- The protocol’s public `LIMITS` and `CHUNK_LIMITS` now use IC Wire 0.31 types. Rust clients passing either constant to IC Wire should update to the 0.31 line.

### 📦 Dependencies

- Adopt IC Wire 0.31.1, Platform Protocol 0.3.11 and Types 0.21.6. Use Testkit 0.110.5 for the qualification client and server launcher, and refresh Toko Tooling to 0.46.8.

## [0.10.0] - 2026-11-25

### ⚠️ Breaking

- Install on fresh backing. Retained artifact identity now includes the full chunk layout, so a cancelled upload cannot prevent another label publishing valid content. A removed label still requires its exact original manifest. [Wasm Store #9 — Unverified manifest geometry retained in a tombstone](https://github.com/dragginzgame/ic-wasm-store/issues/9)

### 📦 Dependencies

- Adopt Platform Runtime 0.23.27, Protocol 0.3.10, Types 0.21.5, Storage 0.80.0, Wire 0.30.2 and Toko Tooling 0.46.4. Payload reclamation uses Storage’s batch deletion.

### 🐛 Fixed

- Reject unauthorized and oversized external ingress before induction. Grant-scoped installer reads retain full authorization in the handler. [Wasm Store #8 — Reject non-controller ingress before induction](https://github.com/dragginzgame/ic-wasm-store/issues/8)
- A current controller can activate the exact maintenance attempt after its captured owner loses controller status. Recovery preserves the original owner and sequence. [Wasm Store #10 — Maintenance admission cannot be reopened after controller rotation](https://github.com/dragginzgame/ic-wasm-store/issues/10)

### 📚 Documentation

- Update the repository and both published crates to the Toko Studios Network Licence v1.1.
- Explain pin retention after controller rotation, verification of uncertified reads and coordinated management-cache cleanup. [Wasm Store #11 — Security review notes](https://github.com/dragginzgame/ic-wasm-store/issues/11)

## [0.9.0] - 2026-11-25

### ⚠️ Breaking

- Consolidate ten Store exports into three. Use query `inspect` (120) for info, status and active pages, update `observe` (121) for replicated info, status, custody, caller-owned pins and removed pages, and update `remove` (122) for phase-checked cancellation or deletion. Existing clients must adopt the matching protocol. Finish outstanding operations with their original pair before switching.
- Remove the controller update `read_chunk`. Controllers can query published chunks through `read` (104). A named installer can use `read_granted` with a grant for an exact pin.
- Rust callers passing the protocol crate’s `LIMITS` or `CHUNK_LIMITS` to ic-wire must use the 0.30 line. Store and its qualification workspace use 0.30.1.

### 🔧 Tooling

- Adopt Toko Tooling 0.46.3 in both workspaces and refresh the managed snapshot.
- Installed qualification now handles deleted working-tree files and refuses to reuse evidence when it cannot inspect a required source directory.

### 🎯 Qualification

- The predecessor rollback test reads progress through the published 0.2.2 API. Store retains its preservation admission, chunk budgets, pin authority and record formats.

## [0.8.0] - 2026-11-22

### ⚠️ Breaking

- Use `observe_preservation` for the active/removed entry contract (Wire 117). Retire the previous frame 113 and the suffixed endpoint. Upgrade callers together after outstanding maintenance is settled.

### ➕ Added

- Let a controller grant one named installer replicated reads of an exact
  pinned release for up to five minutes. Maintenance closure invalidates the
  grants. [Wasm Store #7 — Bounded delivery to a named installer](https://github.com/dragginzgame/ic-wasm-store/issues/7)

## [0.7.0] - 2026-11-21

### ⚠️ Breaking

- Upload and read Wasm in 1 MiB chunks, up to eight per 8 MiB artifact.
  This release requires a fresh Store. Upgrades from the 256 KiB format
  are refused. Rebuild client manifests and upload artifacts to the new Store.
- Adopt IC Wire 0.28. Rust clients that pass Store's `LIMITS` or
  `CHUNK_LIMITS` to `ic_wire` must use 0.28.

## [0.6.0] - 2026-11-20

### ⚠️ Breaking

- Adopt `ic-wire` 0.27. Rust clients that pass Store's `LIMITS` or
  `CHUNK_LIMITS` to `ic_wire` must use 0.27 with the new protocol crate.

### 🧪 Testing

- Adopt Toko Tooling 0.46.0 and check the reviewed Wire manifests in PR CI
  against the mounted contracts and callable exports of the release Wasm.

### 🔧 Changed

- Refresh the locked Platform, Storage and Testkit patch versions.

## [0.5.2] - 2026-11-19

### 🔧 Tooling

- Use the shared compiler installer in CI. Select Rust, its components, and the
  Wasm target from `rust-toolchain.toml` and retain setup failure evidence.
  [WasmStore #6 — Use the shared Rust toolchain installer in CI](https://github.com/dragginzgame/ic-wasm-store/issues/6)

## [0.5.1] - 2026-11-19

### 🔧 Tooling

- Adopt Toko Tooling 0.45.21 in both workspaces and refresh the Platform Runtime
  lock to 0.23.22.
- Refresh the product lock to Storage 0.78.7 and both locks to Wire 0.26.1.
- Document endpoint admission guards and Wire budgets, and group persisted
  record implementations with their types.

## [0.5.0] - 2026-11-19

### ⚠️ Breaking

- Adopt `ic-wire` 0.26 in the product and qualification workspaces. Rust clients
  that pass Store's `LIMITS` or `CHUNK_LIMITS` to `ic_wire` must use 0.26 with
  the new protocol crate. Store endpoint frames and persisted record formats
  stay compatible.

### 🔧 Tooling

- Adopt Platform Runtime 0.23.21 and Protocol 0.3.7. Native builds now type-check
  the canister handlers and state together. IC exports remain Wasm-only.

## [0.4.6] - 2026-11-19

### 🔧 Tooling

- Adopt Toko Tooling 0.45.18 and group Store endpoint declarations in the library
  root with their caller scope and limits.
- Refresh the product lock to Platform Runtime 0.23.20 and Storage 0.78.6.

## [0.4.5] - 2026-11-19

### 🔧 Tooling

- Refresh the product lock to Storage 0.78.5 and both locks to Wire 0.25.2.

### 🧪 Testing

- Group admission tests under the state test module so the suite uses one test
  guard. [WasmStore #5 — Group state admission tests under the existing test module](https://github.com/dragginzgame/ic-wasm-store/issues/5)

## [0.4.4] - 2026-11-19

### 🔧 Tooling

- Adopt Toko Tooling 0.45.16. Compile the private Store state on host and Wasm
  builds, and limit the Wasm target guard to the IC entrypoints.
- Refresh the product lock to Storage 0.78.4 and the qualification lock to
  Testkit 0.110.2.

## [0.4.3] - 2026-11-19

### 🔧 Tooling

- Adopt Toko Tooling 0.45.15 in both workspaces. Simulator and CI setup diagnostics
  use its shared sanitizer for console excerpts and retained artifacts.
- Refresh the product lock to Platform Protocol 0.3.6, Runtime 0.23.18 and Types
  0.21.3, and both locks to Wire 0.25.1. Qualification uses Testkit 0.110.1 with
  the frozen 0.110.0 launcher.
  Defer the optional Testkit 0.110.2 client refresh to the next dependency update.

## [0.4.2] - 2026-11-18

### 🔧 Tooling

- Adopt Toko Tooling 0.45.8 and Wire 0.25.0 in both workspaces.
- Group dependency roles, expand endpoint declarations, separate functions and retain caller Cargo network settings during publication metadata admission.

## [0.4.1] - 2026-11-18

### 🔧 Tooling

- Adopt Toko Tooling 0.45.3 in both workspaces and the authenticated tooling snapshot.
- Derive the CI compiler version from repository policy and clarify publication as the release qualification owner.
- Refresh locked dependencies to Storage 0.78.1 and Wire 0.24.6.

## [0.4.0] - 2026-11-17

### Breaking changes

- Adopt Storage 0.78.0 for the four named allocations. Install on fresh backing. An upgrade over the 0.74.1 directory traps, preserving the old image through IC upgrade rollback. Store record encodings and endpoint identities are unchanged.
- Use Testkit 0.110.0 for the qualification client and server launcher.

### 🔧 Tooling

- Update both workspaces and the installed release validation runner to Toko Tooling 0.45.0.

## [0.3.3] - 2026-11-17

### 🔧 Tooling

- Separate product release qualification from tooling caller regressions, retaining fresh archive admission and both installed suites. Build current qualification Wasm variants once per release verification. Reuse exact installed execution proofs on qualified Linux hosts, preserving successful stages across later failures and re-executing on changed or damaged evidence. Fixes [WasmStore #4 — publication flow](https://github.com/dragginzgame/ic-wasm-store/issues/4).

### 🔧 Changed

- Refresh the product lock selection to Platform Protocol 0.3.5 and Runtime 0.23.17, and the qualification lock to zeroize 1.9.2.
- Retain Wire 0.24.3 and qualification Testkit 0.107.4; defer the optional Testkit 0.109.0 upgrade to dependency maintenance. Keep the frozen 0.106.0 launcher. Storage remains 0.74.1 pending the retained-state capabilities tracked in [Storage #3](https://github.com/dragginzgame/ic-storage/issues/3); the available 0.76.1 release is not adopted here.

To verify a prepared checkout, run `make release-verify`. New checkouts first run
`make install-tools` and `make qualification-setup`. Authorized publication uses
`make publish`, which performs qualification and fresh archive admission.

## [0.3.2] - 2026-11-17

### 🩹 Fixed

- Retain bounded, sanitized CI setup diagnostics for scanner, compiler, repository-tool and simulator failures, preserving the original failure status and reporting artifact availability.

### 🔧 Tooling

- Prepare and admit the frozen Testkit 0.106.0 launcher through the shared Cargo installer. Existing checkouts must rerun `make install-tools`; qualification uses offline admission of the selected launcher.

### 🔧 Changed

- Refresh the compatible product lock selection to Platform Protocol 0.3.3.
- Defer optional upgrades from Protocol 0.3.3 to 0.3.5, Runtime 0.23.15 to 0.23.16 and qualification Testkit 0.107.4 to 0.108.1 to the next dependency-maintenance batch. Keep the explicitly frozen 0.106.0 server launcher.
- Release-time registry review confirms Types 0.21.2, Storage 0.74.1, Wire 0.24.3 and Toko Tooling 0.44.11 match current stable releases.

### ▶️ Try it

From the repository root, prepare the selected tools and simulator, then run installed qualification:

```sh
make install-tools
make qualification-setup
make qualification-test
```

Setup may download tools and the simulator; qualification runs against a local server and should pass all four installed scenarios.

## [0.3.1] - 2026-11-17

### 🩹 Fixed

- Resolve local setup, qualification and publication script paths independently of the caller's `CDPATH`, preserving correct paths and exit statuses for relative invocations.

### 🔧 Changed

- Adopt Platform Protocol 0.3.2 for bounded management-cache messages. Store's selected chunk codecs and public Wire contract remain compatible.
- Refresh compatible lock selections to Platform Runtime 0.23.15, Wire 0.24.3 and Testkit 0.107.4. Retain the explicitly frozen 0.106.0 server-launcher bootstrap; migration to Testkit's newer optional launcher is deferred to the next server-tooling adoption.

## [0.3.0] - 2026-11-16

### ⚠️ Breaking

- Adopt Platform Runtime 0.23.14 and Protocol 0.2.6 for explicit entrypoints and bounded management-cache messages. Controller and oversized-frame refusals now trap (IC reject code 5), replacing the old guard rejection (code 4); callers must treat both as refused requests. Lifecycle arguments are bounded to 16 KiB. Stop and await Stopped before upgrading, then restart. Endpoint names, Wire records and retained Store state are unchanged.

### 🔧 Changed

- Remove the legacy Platform facade from the product graph. Storage 0.74.1 still owns the old Runtime's raw stable-memory adapter; only the new Runtime supplies the executor. Complete removal remains tracked in [Storage #3 — Wasm Store retained-state migration](https://github.com/dragginzgame/ic-storage/issues/3).

### 🔧 Tooling

- Adopt Toko Tooling 0.44.11 through the authenticated installer. Select compatible `thiserror` versions independently in the product and PocketIC qualification workspaces, without a fleet-wide hold.
- Adopt Testkit 0.107.3 for qualification clients, removing its legacy Platform/Host library graph. Server provisioning and command lifetime use the explicitly frozen 0.106.0 launcher outside the qualification graph; callers can also supply an externally owned server URL.

### 🩹 Fixed

- Keep hosted CI asynchronous during publication while enforcing the existing local
  validation gate and clean, unchanged source/archive provenance checks.

- Expose bounded, escaped simulator setup diagnostics locally and in CI, retain the original evidence for seven days, and preserve failure phase/status. CI reports the retained artifact link or missing-upload outcome. Qualify the real failed-download path without network access. Fixes [WasmStore #3 — Move PocketIC preparation diagnostics out of the legacy Testkit library setup call](https://github.com/dragginzgame/ic-wasm-store/issues/3).

## [0.2.4] - 2026-11-16

### 🔧 Tooling

- Adopt Toko Tooling 0.44.5 in the product and qualification workspaces through the authenticated snapshot installer.
- Document and qualify the repository-local shared formatting hook setup for fresh checkouts. Fixes [#1](https://github.com/dragginzgame/ic-wasm-store/issues/1).

## [0.2.3] - 2026-11-16

### ➕ Added

- Add `observe_preservation_v2` (Wire 117): closed-attempt pages explicitly
  distinguish active uploads/releases from removed labels and expose the exact
  comparable order. Historical method 113 and stable encodings are unchanged.
  Fixes [#2](https://github.com/dragginzgame/ic-wasm-store/issues/2).

### 🧪 Tests

- Qualify deletion, replay and cancellation at the 4,096-label ceiling and final cache callbacks after controller revocation or a complete admission close/reopen cycle.
- Reproduce upgrades from the checksum-pinned published 0.2.2 executable and its packaged lockfile.
- Verify quota-rejected restoration preserves tombstones across reopen, and paginate removed labels across mixed names and versions without omissions or duplicates.
- Qualify upgrades while admission is closed: deletion, cancellation, replay and restoration remain fenced, and activation retains its exact maintenance owner.
- Exercise installed removal endpoint authorization, frame budgets, method/direction separation and conflicting-manifest refusal.

### 🔧 Tooling

- Add Linux/macOS hosted qualification and one full-history secret scan per CI run.
- Require successful hosted CI for the exact pushed source and verified Wasm archive provenance before Make publication, with explicit archive paths and failure-path admission tests.

## [0.2.2] - 2026-11-15

### 📚 Documentation

- Clarify fresh compiler setup, exact restoration and retained counters, simulator startup, and the checks maintainers must perform separately before publication.

## [0.2.1] - 2026-11-15

### 📚 Documentation

- Package-specific READMEs distinguish the deployable canister from its passive protocol, with usage, build instructions and registry-safe links. Registry descriptions, documentation links, keywords and categories improve discovery.

## [0.2.0] - 2026-11-15

### ✨ Added

- First crates.io release of `ic-wasm-store-protocol` and `ic-wasm-store`, with registry dependency metadata and publication checks.
- Exact-manifest deletion and upload cancellation reclaim unshared payloads while retaining permanent release identities. The same manifest can be restored; pinned artifacts remain protected.
- Removed manifests can be listed through the replicated tombstone endpoint. Tombstones retain label quota and are included in preservation enumeration.

### ⚠️ Changed

- Once tombstones are written, older executables cannot read those release keys. Consumers must account for tombstones when comparing active listings with retained release counts; payload reclamation does not shrink stable memory or clear the management cache.

### 🐛 Fixed

- Cache preparation checks controller authority again after its final upload reply.

### 🧪 Testing

- Installed qualification exercises management-cache population and reuse, maintenance closure and reopening, and delayed-close replay.
- Installed interleaving cases verify typed failures when admission closes or the initiating controller is revoked during outstanding cache work.
- Developer commands now offer separate protocol/state tests and native/Wasm/qualification lint targets, with their scope listed in `make help`.

## [0.1.0] - 2026-11-15

### ✨ Added

Standalone Store and passive protocol extracted from Canic v0.214.0, with supplier-owned native and installed qualification. Protocol and persistent formats are preserved; package names are now ic-wasm-store and ic-wasm-store-protocol.

### ▶️ Try it

After tool and simulator preparation:

```sh
make test
make build
make qualification-test
```
