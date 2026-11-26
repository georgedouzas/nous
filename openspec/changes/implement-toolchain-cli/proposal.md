# Proposal

## Why

Bootstrap's `toolchain` capability fixes the external contract for the `nous` CLI — the compiled-artifact and run-log formats that make determinism auditable across implementations (bootstrap design D6) — but it fixes neither the implementation nor a v1 slice. Downstream work on the compiler and runtime capabilities needs a runnable `nous` binary to drive end-to-end integration before the eight-command surface is complete. A reference CLI, narrowed to the commands that the compiler and runtime capabilities can actually satisfy at v0, is the next planning dependency.

This change proposes the **v1 reference implementation** of the `toolchain` capability: a single Rust binary named `nous` (bootstrap design D8), distributed as a GitHub Release binary and a PyPI wheel that bundles it (the ruff/uv pattern), exposing a deliberately narrowed command set — `build`, `run`, `replay`, `test`, `lint`, `install` — plus manifest and ignore-file parsing. The audit-oriented commands (`diff`, `compact`, `attest`) and the `--json` machine-readable surface from bootstrap are deferred to later changes so v1 can ship the record/replay loop without blocking on cryptographic attestation design or JSON schema versioning.

This is a delta against the **not-yet-archived** `bootstrap-nous-language` change. It ADDS implementation-specific requirements on top of bootstrap's `toolchain` capability; it does not modify or remove any bootstrap requirement.

## What Changes

- Fix the v1 CLI surface at six commands — `nous build`, `nous run`, `nous replay`, `nous test`, `nous lint`, `nous install` — each with narrowed invariants a conforming reference implementation must satisfy.
- Fix the v1 `.nxc` artifact container: a format header carrying magic bytes, format version, producing toolchain semver, source content hash, and the compiler-assigned call-id map (consistent with bootstrap's artifact-format requirement, narrowed to v1's single supported format version).
- Fix the v1 `nous.toml` manifest schema (`[project]`, `[runtime]`, `[budgets.run]`, `[budgets.function]`, `[build]`, `[log]`, `[dependencies]`, `[python]`) as the only schema a v1 CLI accepts.
- Fix the v1 `nous.lock` file: for every dependency in `[dependencies]`, its resolved PyPI version, source URL, and content hash. v1 resolves only from PyPI; git-sourced dependencies and private registries are deferred.
- Fix `.nousignore` behavior to use `.gitignore` glob syntax, exclude paths from compile/lint/test discovery, and exclude them from the artifact's source content hash.
- Fix the v1 `nous run` and `nous test` log-writing contract: entries are flushed incrementally so a crash leaves a valid replay prefix; each test's log lives in an isolated per-test segment.
- Fix the v1 `nous replay` reporting contract: one-line per non-`replayed` entry status, exit zero if and only if every entry reports `replayed`.
- Explicitly defer `nous diff`, `nous compact`, `nous attest`, the universal `--json` flag, cross-toolchain replay interop verification, parallel build-worker scheduling, git-sourced dependencies, private registries, and `nous install --upgrade` re-resolution to later changes.

## Capabilities

### New Capabilities

<!-- None. This change delta-extends the existing `toolchain` capability. -->

### Modified Capabilities

- `toolchain`: ADDS the v1 reference-implementation requirements — the six-command CLI slice, the `.nxc` v1 format header, the v1 `nous.toml` schema binding, the v1 `nous.lock` PyPI-only shape, the incremental-flush run-log contract, the per-test log-segment contract, and the explicit deferral of `diff`/`compact`/`attest` and the universal `--json` surface.

## Impact

- **Affected code**: Introduces a yet-to-be-created Rust workspace for the `nous` binary and a PyPI wheel packaging layer. No existing code is modified.
- **APIs**: Pins the exit codes, stdout/stderr contract, and on-disk layouts (`.nxc` header, `nous.lock`, run-log prefixes) that downstream automation and the `tooling` capability's trace viewer rely on. Later changes may extend but not break these.
- **Dependencies**: Adds a build-time dependency on Astral's `ruff_python_parser` (per bootstrap D8) and on a Rust HTTP+TOML+hashing stack. Pins Python 3.11+ as the floor runtime for executing `.nxc` artifacts.
- **Systems**: Narrows bootstrap's `toolchain` capability surface for v1 without closing the door on the deferred commands; the deferred commands keep their bootstrap requirements, and later changes will deltify them when their design is settled.
- **Users**: Delivers the first runnable `nous` binary. A developer can `nous install`, `nous build`, `nous run`, `nous replay`, `nous test`, and `nous lint` a project end-to-end, modulo the compiler and runtime capabilities landing their own v0 implementations in parallel.
