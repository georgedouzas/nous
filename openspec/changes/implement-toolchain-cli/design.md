# Design

## Context

See [proposal.md](proposal.md) for motivation. This change is the first implementation-change delta against the still-unarchived `bootstrap-nous-language` proposal. The bootstrap `toolchain` capability fixes an eight-command CLI surface (`build`, `run`, `replay`, `diff`, `compact`, `attest`, plus `lint`/`test`/`install`) together with the compiled-artifact and run-log formats that make Nous programs auditable across conforming toolchains (bootstrap design **D6: Determinism is produced by a toolchain, not by the runtime alone**). The reference implementation is scoped by **D8: Rust for the compiler and CLI**.

Three constraints shape this v1 delta:

- The compiler and runtime capabilities will ship their own v0 implementations in parallel changes; v1 of the CLI must be callable end-to-end against those v0 slices, not against a mature compiler or runtime.
- Cryptographic attestation (`nous attest`) and cross-toolchain interop verification depend on design work (signing-key custody, canonical serialization) that is not justified for the first runnable milestone.
- The universal `--json` surface in bootstrap's toolchain spec commits every command to a versioned JSON schema; publishing that contract before the CLI stabilizes would force schema breakage in every subsequent change.

## Goals / Non-Goals

**Goals:**

- Narrow the bootstrap `toolchain` capability to a v1 command set that the parallel compiler and runtime v0 slices can satisfy.
- Fix the on-disk artifacts a v1 CLI produces (`.nxc` with its format header, `nous.lock`, run logs with incremental flush) tightly enough that later changes extending the CLI cannot silently break them.
- Pin the Rust-based single-binary distribution model from bootstrap D8 as the reference implementation, including the PyPI-wheel bundling of the binary (ruff/uv pattern).
- Keep every behavioral requirement implementable by a small Rust CLI that shells out to the compiler crate and the Python runtime, so the v1 can land as one PR series rather than a quarter-long project.

**Non-Goals:**

- The compiler itself. This change assumes the compiler capability's v0 implementation lands in its own change; v1 of the CLI calls into it.
- The runtime itself. The CLI loads the compiled artifact under CPython via `nous.runtime`; the runtime's v0 implementation is a separate change.
- A locked JSON schema for machine-readable output. Deferred.
- Cross-toolchain replay verification. v1 supports only its own format; later changes will layer a conformance test suite.
- Parallel build-worker scheduling. v1 compiles modules serially.

## Decisions

### D1. v1 ships six CLI commands, not eight; `diff`/`compact`/`attest` are deferred

Bootstrap's `toolchain` capability names eight commands plus `lint`/`test`/`install`. v1 ships `build`, `run`, `replay`, `test`, `lint`, `install`. The three deferred commands all require design work that is independent of the record/replay loop: `diff` needs a canonical in-memory comparison model, `compact` depends on `satisfies` checkpoint semantics from the stdlib landing first, `attest` requires a signing-key custody and canonical-serialization design. Deferring them lets v1 ship the read/write loop without wedging on those designs.

The bootstrap requirements for the three deferred commands remain in force — a conforming v2 implementation must satisfy them — but v1's reference CLI is allowed to exit with a "command not yet implemented in v1" message. v1's spec delta declares this explicitly so reviewers can audit the narrowing.

**Alternatives considered:** Ship stub implementations that always exit non-zero (confusing for users; looks like a bug). Push `test`/`lint`/`install` out of v1 too (eliminates the core developer loop — a Nous project can be built but not developed or tested).

### D2. The `.nxc` v1 format header is magic + u32 version + three framed fields

The v1 artifact is a single file with a fixed 16-byte header followed by three length-prefixed fields: the producing toolchain's semver string, the source content hash, and a CBOR-encoded call-id map. After the header, the file is a ZIP of the compiled `.py` tree, the `.pyi` stub tree, and the source map. Framing the header before the ZIP payload lets `nous run` reject an unsupported format version without reading the archive. The magic bytes are `b"NOUS\x00\x01.NXC"`; v1 is format version `1`.

The bootstrap toolchain spec's requirement that the artifact be versioned and self-describing is satisfied by this layout; later changes extending the artifact (e.g., to carry a signed attestation) will bump the format version, not reshape the header.

**Alternatives considered:** Plain ZIP with a manifest entry (forces full central-directory read before version check; slow and attack-surface-y for malformed inputs). Protobuf-wrapped payload (adds a schema dependency without buying anything over CBOR + ZIP). A novel container (unforced work).

### D3. v1 writes the run log append-only with per-entry fsync, not batch

Bootstrap's toolchain spec requires that a crashed `nous run` leave a valid replay prefix. v1 implements this literally: each log entry is serialized, appended to the file, and the file descriptor is `fsync`'d before the entry's producing semantic or side-channel call returns. This is slower than batched flushing but makes the crash-prefix contract verifiable without recovery heuristics. A later change may add a batch-with-periodic-fsync mode behind a manifest knob; v1 does not expose that knob.

**Alternatives considered:** Buffer and flush every N entries (produces torn logs on crash; forces the replay path to tolerate partial entries). Use a write-ahead log with a separate manifest (more moving parts than v1 justifies).

### D4. `nous install` resolves only from PyPI; git and private registries are deferred

v1 treats `[dependencies]` as a map of `name = "version-spec"` entries resolved against the public PyPI index. The resolved `nous.lock` entry carries the resolved version string, the PyPI source URL for the specific wheel or sdist chosen, and its SHA-256 content hash. Git-sourced dependencies, private registries, and `--upgrade` re-resolution are deferred to a later change. v1's `nous install` with no lockfile resolves; with a lockfile present, it verifies hashes and installs; `--upgrade` is accepted but errors with a "deferred to a later change" message.

**Alternatives considered:** Full uv-style resolver surface (big dependency, re-implements pip's config layer). No dependency resolver at v1 (forces projects to vendor every dependency; blocks the stdlib from being reusable via pip).

### D5. Single Rust binary, distributed per bootstrap D8

The reference CLI is a single Rust binary named `nous`, distributed as:

- A pre-built binary attached to each tagged GitHub Release (one per supported target triple).
- A PyPI wheel (`pip install nous`) that bundles the platform-matching binary and exposes it as a console script, mirroring the ruff and uv distribution models. Installing the wheel does not require a pre-existing Python toolchain — the binary runs standalone and only reaches for Python when executing `nous run`/`nous replay`/`nous test`.
- A Homebrew tap for macOS and Linux (deferred to a packaging follow-up; not a v1 requirement).

The binary embeds the compiler as a Rust crate (per bootstrap D8, built over Astral's `ruff_python_parser`) and shells out to CPython for `nous run`, `nous replay`, and `nous test`. The embedded Python code is `import nous.runtime; nous.runtime.run(...)` — the reference runtime from the parallel runtime-implementation change.

**Alternatives considered:** Ship the CLI as a pure Python entry point (per bootstrap D8's rejected "Python everywhere" option; same v1 blocker — the parser and CLI become the bottleneck). Ship as a static Go binary (no Python-parser crate ecosystem to leverage).

### D6. Manifest schema is fixed at v1; unknown sections and fields are build errors

v1 freezes the `nous.toml` section list at exactly the bootstrap-named eight sections. A manifest with an unknown top-level section fails `nous build`, `nous lint`, `nous test`, and `nous install` identically, naming the offending section. Unknown keys inside a known section are a warning in v1 (so the schema can evolve without a lockstep CLI upgrade) but become an error at the next edition bump. This matches bootstrap's "schema MUST be fixed and versioned per `nous-edition`" requirement.

**Alternatives considered:** Warn-only on unknown sections (reviewers were explicit that silent acceptance breaks determinism-of-build). Hard-reject unknown keys too (blocks forward-compat migrations).

### D7. `.nousignore` behavior mirrors `.gitignore` exactly, with no Nous-specific extensions

v1's `.nousignore` uses the identical glob grammar as `.gitignore` (negation, directory anchors, `**` recursion, comments with `#`, trailing-slash directory match). Excluded paths are skipped by discovery in `build`, `lint`, and `test`, and are excluded from the source content hash recorded in the `.nxc` header. No Nous-specific pragmas are added — the goal is zero cognitive overhead for anyone who has read a `.gitignore`.

**Alternatives considered:** Introduce a dedicated grammar (reinvents the wheel). Unify with `pyproject.toml`'s exclude list (couples two unrelated manifests).

## Risks / Trade-offs

- **Risk:** v1's PyPI-only install (D4) blocks teams that need a private index or git dependencies from using Nous at all. → Mitigation: the deferred-commands requirement in the spec delta makes this an explicit, time-bounded gap; the first follow-up change extends `install`.
- **Risk:** The `--json` deferral (bootstrap required it on every command) means v1's downstream automation parses human output. → Mitigation: v1's human output is stable and line-oriented; the follow-up change layers `--json` without changing the human surface.
- **Risk:** Per-entry fsync on the run log (D3) may dominate wall time for log-heavy workloads. → Mitigation: measured in the compiler/runtime integration change; if a batched mode lands, it opts in via manifest, preserving the default crash-prefix contract.
- **Risk:** Freezing the artifact header at v1 (D2) commits later changes to a version-bump migration for any header change. → Mitigation: the three framed fields are expressive enough (CBOR map) that most additions are new map keys, not header reshuffles.
- **Trade-off:** Shipping the CLI as a Rust binary before the compiler is complete forces a Rust-crate seam between the CLI and the compiler that would not exist in a pure-Python v0. Acceptable because the seam is where ruff's architecture already wins, and because v1's CLI commands are thin orchestration.

## Open Questions

- The Homebrew tap and conda-forge recipes: are they a v1 distribution channel or a follow-up? Current answer: follow-up; v1 ships GitHub Release binaries and the PyPI wheel.
- Whether `nous run` and `nous replay` should accept `--log -` for stdin/stdout log piping. Current answer: no in v1 (files only); revisit when the trace viewer from the `tooling` capability lands.
- The exact Python-version-floor the embedded runtime requires. Current answer: 3.11+ matches bootstrap design; v1 verifies this at `nous run` startup and errors loudly on older interpreters.
