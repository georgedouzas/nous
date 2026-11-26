# Tasks

## 1. Rust workspace and binary skeleton

- [ ] 1.1 Create a `crates/` workspace with a `nous-cli` binary crate, a `nous-artifact` library crate for `.nxc` header read/write, a `nous-manifest` library crate for `nous.toml` parsing, and a `nous-ignore` library crate for `.nousignore` matching. Verify by running `cargo build --workspace` with no errors.
- [ ] 1.2 Wire `nous-cli` to depend on the compiler-implementation change's compiler crate via a workspace path dependency. Verify by compiling with the compiler crate stubbed to a no-op `build()`.
- [ ] 1.3 Add a top-level `clap`-based CLI accepting exactly the six v1 subcommands (`build`, `run`, `replay`, `test`, `lint`, `install`) plus the three deferred names (`diff`, `compact`, `attest`). Verify with a snapshot test of `nous --help`.

## 2. `.nxc` v1 container

- [ ] 2.1 Implement the v1 header read/write per design.md D2: magic `b"NOUS\x00\x01.NXC"`, format version `1`, framed fields for toolchain semver, source content hash, and CBOR call-id map. Verify by round-tripping a fixture header through write-then-read with byte-for-byte equality.
- [ ] 2.2 Implement the ZIP-payload layer that follows the header (compiled `.py`/`.pyi`/source-map tree). Verify by extracting a fixture artifact and diffing against the original tree.
- [ ] 2.3 Implement the pre-payload version check in `nous run` and `nous replay`: refuse any non-`1` format version before reading the ZIP. Verify by constructing a fixture with format version `2` and asserting non-zero exit with the version name on stderr.

## 3. `nous build` orchestration

- [ ] 3.1 Implement `nous build <source-root> -o <artifact>` that walks the source tree honoring `.nousignore`, computes the source content hash, invokes the compiler crate, and writes the `.nxc`. Verify against a fixture project producing a byte-stable artifact across two runs.
- [ ] 3.2 Record the source content hash with `.nousignore`-excluded paths omitted. Verify by adding a file under an ignored glob and asserting the recorded hash does not change.
- [ ] 3.3 Fail the build when the compiler crate reports a reject-list violation, propagating the offending call site and rule id to stderr. Verify with a fixture containing `exec("x = 1")`.

## 4. `nous run` with per-entry flush

- [ ] 4.1 Spawn CPython and invoke `nous.runtime.run(artifact_path, input, log_path)` (per the parallel runtime-implementation change). Verify end-to-end against a fixture that writes one semantic entry.
- [ ] 4.2 Confirm the runtime's log-writer uses per-entry fsync so a kill mid-run leaves a replayable prefix. Verify with a kill-after-N-entries integration test that feeds the truncated log to `nous replay` and expects a `missing`-at-entry-N result.
- [ ] 4.3 Print the program's `Answer[T]` return value to stdout in a stable line format. Verify with a fixture whose entry returns a known value.

## 5. `nous replay` reporting and exit code

- [ ] 5.1 Call the runtime's replay entrypoint with the supplied log path and collect per-entry statuses. Verify with a fully `replayed` fixture asserting empty stdout and exit 0.
- [ ] 5.2 Print one line per `diverged` or `missing` entry — "`<call_id> <status>`" — and exit non-zero. Verify with a mutated-artifact fixture that produces one `diverged` entry.
- [ ] 5.3 Confirm no output is produced on a fully `replayed` run. Verify by snapshot-testing stdout equals the empty string.

## 6. `nous test` with per-test segments

- [ ] 6.1 Build the source tree, then discover every `@test`-decorated function per the stdlib capability's collection rule. Verify against a fixture declaring two `@test` functions and asserting both are collected.
- [ ] 6.2 Run each test in isolation under its own log segment (separate file in a `logs/` dir keyed by the test's call id). Verify by inspecting the segment files produced.
- [ ] 6.3 Confirm a failure in one test does not short-circuit the remaining tests, and the aggregate exit code is non-zero iff any test failed. Verify with a fixture mixing passing and failing tests.

## 7. `nous lint` standalone

- [ ] 7.1 Invoke only the compiler's determinism-linter pass (no codegen, no artifact emission) over the source tree. Verify by asserting no `.py`/`.pyi`/`.nxc` is written during a lint run.
- [ ] 7.2 Print one line per violation naming the call site and the matched rule id. Verify with a fixture containing a reject-list pattern.
- [ ] 7.3 Confirm a clean tree produces empty stdout and exit 0. Verify with a reject-list-free fixture.

## 8. `nous install` and `nous.lock`

- [ ] 8.1 Parse `[dependencies]` from `nous.toml` and resolve each entry against the public PyPI index using a Rust HTTP client. Verify against a fixture manifest listing one pinned dependency.
- [ ] 8.2 Write `nous.lock` with one entry per dependency carrying resolved version, PyPI source URL, and SHA-256 content hash. Verify by snapshot-testing the lockfile against a fixed PyPI fixture replay.
- [ ] 8.3 On subsequent `nous build` and `nous install`, verify SHA-256 hashes against the lockfile before use; fail on mismatch. Verify by tampering a cached wheel and asserting non-zero exit.
- [ ] 8.4 Accept `nous install --upgrade` and exit non-zero with a "deferred to a later change" diagnostic. Verify with a snapshot test.

## 9. `nous.toml` v1 schema

- [ ] 9.1 Define a Rust struct hierarchy matching the eight v1 sections (`[project]`, `[runtime]`, `[budgets.run]`, `[budgets.function]`, `[build]`, `[log]`, `[dependencies]`, `[python]`). Verify by parsing a reference-complete fixture into the struct.
- [ ] 9.2 Reject any unknown top-level section at parse time, naming the offending section. Verify with a fixture adding `[plugins]` and asserting all four commands fail identically.
- [ ] 9.3 Warn (not error) on unknown keys inside a known section. Verify with a fixture carrying `[runtime].nonexistent_key` and asserting a stderr warning line plus a successful exit.

## 10. `.nousignore`

- [ ] 10.1 Integrate a `.gitignore`-grammar matcher (e.g., the `ignore` crate) and exclude matches from `build`, `lint`, and `test` discovery walks. Verify with a fixture directory tree asserting matched paths are not visited.
- [ ] 10.2 Thread the ignore matcher into the source-content-hash walker so excluded paths do not contribute. Verify by adding a file under an ignored glob and asserting the recorded hash does not change.

## 11. Deferred-command and `--json` diagnostics

- [ ] 11.1 Implement `diff`, `compact`, and `attest` as subcommands that unconditionally exit non-zero with "`<command>` is deferred to a later change" on stderr. Verify with three snapshot tests.
- [ ] 11.2 Reject `--json` on every v1 command with "`--json` is deferred to a later change" on stderr and a non-zero exit before any work runs. Verify with snapshot tests across all six v1 commands.

## 12. Distribution

- [ ] 12.1 Add a release workflow that builds pre-stripped binaries for `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu`, `x86_64-apple-darwin`, `aarch64-apple-darwin`, and `x86_64-pc-windows-msvc`, and attaches them to each tagged GitHub Release. Verify with a dry-run release on a pre-release tag.
- [ ] 12.2 Add a PyPI wheel builder that bundles the platform-matching binary and exposes a `nous` console script. Verify by `pip install`-ing the wheel in a fresh venv and running `nous --version`.

## 13. Validation handoff

- [ ] 13.1 Run `openspec validate implement-toolchain-cli --strict` and confirm success.
- [ ] 13.2 Run `openspec show implement-toolchain-cli` and verify the printed summary lists this proposal, design, one spec delta under `toolchain`, and this tasks file.
- [ ] 13.3 Confirm this change does not MODIFY any bootstrap requirement by diffing `specs/toolchain/spec.md` against bootstrap's `toolchain/spec.md` and asserting no removed or renamed requirement headings.
