# Delivery qualification and recovery

For authorized delivery, run `make qualification-setup` once to prepare the
managed simulator, then `make publish` from clean, committed, and pushed
source. Publication runs the full product gate, admits fresh Wasm package archives and
verifies their pushed-source provenance, then uses Cargo to verify and upload
both crates. `PACKAGE` narrows the registry upload roster. The product gate
covers both crates for every publication.

Use `make release-verify` for standalone qualification or `make publish-check`
for a registry dry run. Both run the product gate. `make ci` also checks the
Wire baseline and tooling fixtures. Run the tooling fixtures when their callers
change. Hosted Linux and macOS qualification and the history secret scan run
asynchronously. Pending hosted results alone do not block routine patch
publication. Resolve or explicitly disposition known relevant failures and
follow applicable repository protections. Report package publication and hosted
CI status separately. Canister deployment belongs to the consumer.

## Installed evidence

The release runner builds the original Store, the maintenance candidate, and
the incompatible-settings fixture before admitting the installed test binary.
On Linux x86-64, Toko Tooling can reuse an exact installed execution proof.
Other hosts and explicit simulator, Wasm, loader, or test-runtime overrides
execute through the ordinary runner.

The proof binds the Git-visible source inventory, manifests and locks, tooling,
actual executables and Wasm files, linked libraries, command, host, and bounded
environment. Extend the observer when tests take new external inputs. Changed
inputs or damaged proofs require a new execution. Drift during execution
prevents admission. The runner records whether it executed or reused the suite.
Native tests, compilation, archive admission, and registry admission run fresh.

Proofs are under `target/installed-evidence/stages`. Each invocation writes
its environment and admission to a unique `selection.*` directory under
`target/installed-evidence`. The source label describes working file contents.
Publication checks clean Git and pushed-source identity independently.

## Recovery

- Repair compilation or test failures and rerun the owning command. Failed
  installed runs produce no successful proof.
- Retry publication after fixing archive or provenance failures. The installed
  proof can be reused if its inputs still match.
- Preserve evidence from interrupted attempts. Readmit a complete original
  proof through the runner. Missing or damaged evidence requires execution.
- After an uncertain upload, inspect the publication attempt under
  `target/publication/`. Check registry versions, checksums, and archive source
  identity before retrying. Use `PACKAGE` to select a verified unpublished crate.
- Inspect the owner and state of an occupied publication or installed-preparation
  lock before recovery. Keep the inputs stable throughout qualification and
  delivery.
