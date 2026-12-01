# Revision 12 verification

Local target: Windows 11 Pro x64 build 26300. Rust 1.100.0, `windows-service` 0.8.1 (MIT or Apache-2.0), and Windows SCM. Cargo pins the wrapper and its dependencies. The fixture is the compiled ShieldPlus service executable.

| Scenario | Command or procedure | Evidence |
|---|---|---|
| Service and test compile in the actual workspace | `cargo test -p shieldplus-service --no-run` | Local exit 0. Compiled both service entry points and the native SCM test. |
| Service crate lint | `cargo clippy -p shieldplus-service --all-targets --locked -- -D warnings` | Local exit 0 after extracting the CI fixture registration into a helper. |
| Frontend regression | `npm run typecheck` and `npm run test` in the desktop app | Local exit 0 for both. Eight frontend tests passed. |
| Local SCM core lifecycle | `cargo test -p shieldplus-service --locked --test scm_lifecycle -- --ignored --nocapture` on a GitHub-hosted Windows runner | Expected: absent → registered and stopped → running → graceful stop → restart. Force termination twice and verify one recovery. Remove the service and its executable. See the `service` job in [Foundation CI](https://github.com/Adrian463588/ShieldPlus/actions/workflows/ci.yml) for the run attached to this revision's PR. |
| Windows 11 lab acceptance | Boot startup, shutdown, sleep/resume, desktop reconnect, unprivileged access and service installation via a product installer | NOT RUN. The hosted fixture exercises the SCM slice. The product service IPC, installer hooks and worker persistence are still open. |

The existing Quick Scan and SQLite history remain in the desktop development path. Measure service and scanner resource usage together after the service owns the worker and persistent job queue.
