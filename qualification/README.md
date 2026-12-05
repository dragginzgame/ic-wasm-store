# Installed Store qualification

After [development setup](../README.md#development), run from the repository root:

```sh
make qualification-setup
make qualification-test
```

`make install-tools` installs the reviewed `ic-testkit-server` launcher. Setup
prepares and admits the PocketIC bundle. The tests use the Testkit client from
the qualification lockfile and receive the server URL from the runner.
The launcher stops the server when the test command finishes.

| Override | Use |
| --- | --- |
| `TESTKIT_RELEASE_LAUNCHER` | Select a separately prepared 0.111.0 launcher |
| `IC_TESTKIT_SERVER_DIRECTORY` | Select the managed bundle directory. The default is `target/qualification/server-0.111.0` |
| `IC_TESTKIT_POCKET_IC_URL` | Run `make qualification-test` against a caller-owned simulator. Local bundle preparation is optional for this path. The caller owns server lifetime and cleanup |
| `QUALIFICATION_TEST` | Filter by name, e.g. `make qualification-test QUALIFICATION_TEST=incompatible_settings_are_rejected_without_losing_upload` |

The runner builds the normal Store, the maintenance candidate, and the
incompatible-settings fixture under `target/qualification/`. The
`maintenance-candidate` and `incompatible-settings-fixture` features are for
qualification executables only.

## Coverage

- Ingress refusal before induction, caller authorization, request sizes and
  header identity. Includes grant-scoped reads and grant invalidation.
- Resuming an 8 MiB upload across upgrade, shared payloads, immutable labels,
  and exact chunk reconstruction.
- Capacity and reclamation at 4,096 retained labels, pins, tombstones, replay,
  and exact restoration.
- Management-cache population and reuse, with callback fences for controller
  revocation and admission close/reopen.
- Closed preservation scans, exact activation, and recovery after controller
  rotation.
- Upgrade refusal on the incompatible settings tag. After rollback the
  original fixture publishes its retained upload.

These scenarios establish installed Store behavior in PocketIC. Canic owns
fleet qualification and installation tests.

## Setup diagnostics

A failed setup reports the current evidence directory and bounded, sanitized
diagnostics. Hosted CI retains selected setup diagnostics for seven days.
Use `make test-server-diagnostics` and `make test-setup-evidence` to exercise
those failure paths. See the [delivery guide](../docs/operations/delivery.md)
for release evidence and recovery.
