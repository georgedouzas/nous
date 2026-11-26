# Spec Delta

## Purpose

Narrows bootstrap's `toolchain` capability to the v1 reference CLI: a single Rust binary named `nous` that exposes six commands (`build`, `run`, `replay`, `test`, `lint`, `install`), pins the v1 `.nxc` container format and `nous.lock` shape, binds the `.gitignore`-style `.nousignore` behavior, and explicitly defers the audit-oriented commands (`diff`, `compact`, `attest`) and the universal `--json` surface to later changes. Behavior requirements live here; the Rust-binary distribution model is fixed in [design.md](../../design.md) per bootstrap design D8.

## ADDED Requirements

### Requirement: `nous build` emits a v1 `.nxc` artifact with a fixed format header

The v1 CLI SHALL expose `nous build <source-root> -o <artifact>` that invokes the compiler capability over `<source-root>`, bundles the compiled `.py`/`.pyi`/source-map tree into a single file at `<artifact>`, and writes a fixed-layout header carrying magic bytes, format version `1`, the producing toolchain's semver, the source content hash, and the compiler-assigned call-id map. This narrows bootstrap's artifact-format requirement to v1's single supported format version.

#### Scenario: Build writes a v1 artifact

- **WHEN** `nous build ./src -o app.nxc` succeeds on a valid source tree
- **THEN** `app.nxc` begins with the v1 magic bytes and format version `1`
- **AND** its header exposes the producing toolchain semver, source content hash, and call-id map
- **AND** the command exits zero

#### Scenario: Unknown header version refuses before reading the payload

- **WHEN** `nous run` or `nous replay` opens a file whose header declares a format version other than `1`
- **THEN** the command exits non-zero without loading the archive payload
- **AND** names the unsupported version on standard error

### Requirement: `nous run` executes the artifact under the reference runtime and flushes log entries incrementally

The v1 CLI SHALL expose `nous run <artifact> --input <file> --log <path>` that loads the artifact under CPython via `nous.runtime`, invokes the entry function declared in `[project].entry` on the input, and writes each run-log entry to `<path>` with per-entry flush-to-disk before the producing call returns. A crash or kill mid-run MUST leave a byte-aligned prefix that `nous replay` can load.

#### Scenario: Run writes a per-entry-flushed log and prints the return value

- **WHEN** `nous run app.nxc --input in.json --log run.log` completes
- **THEN** `run.log` contains one entry per semantic and side-channel call in run order
- **AND** every entry was flushed before its producing call returned
- **AND** the program's return value is printed to standard output

#### Scenario: Crash mid-run leaves a replayable prefix

- **WHEN** `nous run` is killed between log entries
- **THEN** the on-disk log is a byte-aligned prefix of the intended log
- **AND** `nous replay` loads it and surfaces the truncation at the first missing entry

### Requirement: `nous replay` prints one line per non-replayed entry and exits zero iff every entry reports `replayed`

The v1 CLI SHALL expose `nous replay <artifact> --log <path>` that re-executes the artifact under the supplied log, printing nothing on a fully `replayed` log and one line per `diverged` or `missing` entry otherwise. The exit code MUST be zero if and only if every entry reports `replayed`; any non-`replayed` entry MUST produce exit code non-zero.

#### Scenario: Clean replay is silent and exits zero

- **WHEN** `nous replay app.nxc --log run.log` finds every entry reporting `replayed`
- **THEN** standard output is empty
- **AND** the command exits zero

#### Scenario: Divergence and missing entries print one line each

- **WHEN** replay encounters at least one `diverged` or `missing` entry
- **THEN** the command prints one line per such entry naming its call id and status
- **AND** exits non-zero

### Requirement: `nous test` discovers `@test` functions and runs each under its own run-log segment

The v1 CLI SHALL expose `nous test <source-root>` that builds the source tree, discovers every `@test`-decorated function per the stdlib capability, and runs each in isolation under a per-test run-log segment. The command MUST exit zero if and only if every discovered test passes; a failure in one test MUST NOT prevent remaining tests from running.

#### Scenario: Each test runs under an isolated log segment

- **WHEN** `nous test src` executes a source tree with `@test`-decorated functions `t1` and `t2`
- **THEN** `t1` and `t2` each run under their own run-log segment
- **AND** a failure in `t1` does not prevent `t2` from running

#### Scenario: Exit code reflects the aggregate result

- **WHEN** every discovered test passes
- **THEN** `nous test` exits zero
- **WHEN** at least one test fails
- **THEN** `nous test` exits non-zero

### Requirement: `nous lint` runs the determinism linter without compiling

The v1 CLI SHALL expose `nous lint <source-root>` that invokes only the determinism-linter pass defined by bootstrap's `python-compat` reject-list — no code generation, no artifact emission. The command MUST exit non-zero on any violation and MUST print each offending call site together with the matched rule id.

#### Scenario: Lint reports violations without producing an artifact

- **WHEN** `nous lint src` runs over a tree containing `exec("...")`
- **THEN** no `.nxc` or `.py` file is written to disk
- **AND** the command prints the offending call site and the matched rule id
- **AND** exits non-zero

#### Scenario: Clean source passes lint with zero output

- **WHEN** `nous lint src` runs over a tree with no reject-list violations
- **THEN** the command exits zero
- **AND** standard output is empty

### Requirement: `nous install` resolves `[dependencies]` against PyPI and writes `nous.lock`

The v1 CLI SHALL expose `nous install` that resolves every entry in the manifest's `[dependencies]` section against the public PyPI index and writes `nous.lock` listing, for each dependency, the resolved version string, the PyPI source URL of the chosen wheel or sdist, and its SHA-256 content hash. A subsequent `nous build` or `nous install` MUST verify the recorded hashes before using the cached dependencies.

#### Scenario: Install writes a complete lockfile

- **WHEN** `nous install` runs against a manifest with `[dependencies]` entries
- **THEN** `nous.lock` lists every dependency with resolved version, PyPI source URL, and SHA-256 content hash

#### Scenario: Build verifies locked hashes before use

- **WHEN** `nous build` runs with a `nous.lock` present
- **THEN** the build verifies the SHA-256 of every cached dependency against the lockfile
- **AND** fails if any hash does not match

### Requirement: `nous.toml` v1 schema is fixed at eight sections and unknown sections are build errors

The v1 CLI SHALL parse `nous.toml` against a fixed schema whose only recognized top-level sections are `[project]` (with keys `name`, `version`, `nous-edition`, `entry`), `[runtime]` (`model`, `seed`, `temperature`), `[budgets.run]`, `[budgets.function]`, `[build]`, `[log]`, `[dependencies]`, and `[python]`. An unknown top-level section MUST fail `build`, `lint`, `test`, and `install` identically with an error that names the offending section.

#### Scenario: Known sections populate the build

- **WHEN** a `nous.toml` populates every v1 section with valid keys
- **THEN** `nous build`, `nous lint`, `nous test`, and `nous install` all succeed against it
- **AND** each command observes the values declared in the sections it consumes

#### Scenario: Unknown section fails every command

- **WHEN** a `nous.toml` adds an unrecognized top-level section `[plugins]`
- **THEN** each of `nous build`, `nous lint`, `nous test`, and `nous install` exits non-zero
- **AND** names `[plugins]` as the offending section

### Requirement: `.nousignore` uses `.gitignore` glob syntax and excludes paths from discovery and the source hash

The v1 CLI SHALL honor a `.nousignore` file at the project root whose grammar is identical to `.gitignore` (negation with `!`, directory-anchored patterns, `**` recursion, `#` comments, trailing-slash directory match). Excluded paths MUST NOT be read by `build`, `lint`, or `test` discovery and MUST NOT contribute to the source content hash recorded in the `.nxc` header.

#### Scenario: Excluded paths are not discovered

- **WHEN** `.nousignore` contains `vendor/**/*.nous`
- **THEN** `nous build`, `nous lint`, and `nous test` skip every matching path
- **AND** no error is reported for syntax inside those paths

#### Scenario: Excluded paths do not affect the source content hash

- **WHEN** a build runs twice and only files matching `.nousignore` differ between the two trees
- **THEN** both builds record the same source content hash in the `.nxc` header

### Requirement: v1 CLI defers `nous diff`, `nous compact`, and `nous attest` to later changes

The v1 CLI SHALL recognize the command names `diff`, `compact`, and `attest` and SHALL exit non-zero with a diagnostic naming each command as "deferred to a later change". This narrows the bootstrap toolchain requirement that names these commands; the bootstrap requirements for those commands remain in force for a conforming v2 toolchain.

#### Scenario: Deferred commands exit with a deferral diagnostic

- **WHEN** `nous diff a.log b.log`, `nous compact run.log`, or `nous attest --artifact a.nxc --log r.log --key k.pem` is invoked
- **THEN** the command exits non-zero
- **AND** standard error names the command as deferred to a later change

### Requirement: v1 CLI defers the universal `--json` machine-readable flag to a later change

The v1 CLI SHALL NOT accept a `--json` flag on any command. A `--json` argument MUST be rejected with an "unknown flag, deferred to a later change" error. This narrows the bootstrap toolchain requirement that every command accept a versioned JSON output; the bootstrap requirement stays in force for a conforming v2 toolchain.

#### Scenario: `--json` is rejected on every v1 command

- **WHEN** `--json` is passed to `build`, `run`, `replay`, `test`, `lint`, or `install`
- **THEN** the command exits non-zero before doing any work
- **AND** names the flag as deferred to a later change
