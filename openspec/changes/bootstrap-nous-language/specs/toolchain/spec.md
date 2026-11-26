# Spec Delta

## Purpose

Defines the chain of programs and the artifacts they exchange — the compiled artifact with its stable call-id map (produced by the `compiler` capability), the determinism linter, the run-log store format, and the CLI entrypoints `nous build`, `nous run`, `nous replay`, `nous diff`, `nous compact`, and `nous attest` — such that any conforming toolchain can replay a run log produced by any other conforming toolchain.

## ADDED Requirements

### Requirement: `nous build` invokes the compiler to produce a compiled artifact

The CLI SHALL expose `nous build <source-root> -o <artifact>` that invokes the `compiler` capability over every `.nous` module under `<source-root>` and emits a single compiled artifact plus the `.py` + `.pyi` + source-map sidecar tree. The artifact MUST include the stable call-id map per the compiler capability. Two builds of the same source tree MUST produce artifacts with identical call-id maps.

#### Scenario: Build emits a compiled artifact

- **WHEN** `nous build ./src -o app.nxc` runs on a tree of `.nous` modules
- **THEN** the command writes `app.nxc` containing the compiled program and its call-id map
- **AND** exits zero

#### Scenario: Call-id map is stable across builds

- **WHEN** the same source tree is built twice on different machines
- **THEN** both artifacts carry the same call-id map for every semantic call site

### Requirement: The compiled artifact format is versioned and self-describing

The compiled artifact SHALL carry a format version, the semver of the toolchain that produced it, a content hash of the source tree, and the call-id map. A conforming `nous run` or `nous replay` MUST refuse an artifact whose format version it does not recognize rather than attempt a partial load.

#### Scenario: Format fields are present

- **WHEN** a consumer inspects a compiled artifact
- **THEN** the format version, producing toolchain version, source content hash, and call-id map are all readable

#### Scenario: Unknown format version is refused

- **WHEN** `nous run` is given an artifact with a format version it does not recognize
- **THEN** the run refuses to start
- **AND** names the unsupported version

### Requirement: The determinism linter rejects the uncontainable Python patterns

A `nous build` run SHALL invoke a determinism linter whose reject-list is defined by the `python-compat` capability: `exec`, `eval`, dynamic `compile`/`__import__`, multithreading/`multiprocessing`, reassignment of `sys.modules` or `nous.runtime` recording hooks, `ctypes` without declared wrapping, and `subprocess` not routed through a declared tool. All other Python constructs — including constructs that read side-channels — MUST be accepted; the runtime records them per the runtime capability.

#### Scenario: Linter rejects an uncontainable pattern

- **WHEN** a source file contains `exec("x = 1")` or `threading.Thread(...)`
- **THEN** `nous build` exits non-zero
- **AND** names the offending call site and the rule id

#### Scenario: Linter accepts a recorded side-channel

- **WHEN** a source file calls `time.time()` or `random.random()`
- **THEN** `nous build` emits the artifact
- **AND** the runtime records the call per the runtime capability

### Requirement: `nous run` writes a run log alongside the program's return value

The CLI SHALL expose `nous run <artifact> --input <file> --log <path>` that executes the artifact against the given input and writes the run log to `<path>` in the run-log store format. The run log MUST be written incrementally so that a crashed or killed run leaves a valid prefix.

#### Scenario: Run writes a log and a return value

- **WHEN** `nous run app.nxc --input in.json --log run.log` completes
- **THEN** `run.log` contains every semantic call in run order
- **AND** the program's return value is printed to standard output

#### Scenario: Crash leaves a valid prefix

- **WHEN** `nous run` is killed mid-execution
- **THEN** the written log is a valid prefix that `nous replay` can load
- **AND** replay surfaces the truncation at the first missing entry

### Requirement: `nous replay` re-executes against a run log and reports per-entry status

The CLI SHALL expose `nous replay <artifact> --log <path>` that re-executes the artifact under the supplied run log. The command MUST print, for every entry in the log, one of `replayed`, `diverged`, or `missing` as defined by the tooling capability. The command MUST exit zero if and only if every entry reports `replayed`.

#### Scenario: Clean replay exits zero

- **WHEN** `nous replay app.nxc --log run.log` finds every entry reporting `replayed`
- **THEN** the command exits zero

#### Scenario: Divergence or missing exits non-zero

- **WHEN** at least one entry reports `diverged` or `missing`
- **THEN** the command exits non-zero
- **AND** prints a line per non-`replayed` entry

### Requirement: `nous diff` compares two run logs

The CLI SHALL expose `nous diff <log-a> <log-b>` that reports, per matched call id, whether the two logs agree on inputs hash, verdict, confidence, and consumed cost. The command MUST exit zero when the logs agree on every matched call id and non-zero otherwise.

#### Scenario: Agreeing logs exit zero

- **WHEN** two logs produced by the same artifact and inputs are diffed
- **THEN** every matched call id is reported as agreeing
- **AND** the command exits zero

#### Scenario: Disagreeing logs exit non-zero

- **WHEN** two logs disagree on at least one matched call id
- **THEN** the command exits non-zero
- **AND** names each disagreeing field and call id

### Requirement: `nous compact` compacts a run log across checkpoints

The CLI SHALL expose `nous compact <log>` that compacts the log across the checkpoints published by `satisfies` per the runtime capability. The compacted log MUST replay to the same verdicts as the input log for every surviving segment.

#### Scenario: Compacted log replays identically

- **WHEN** `nous compact run.log` writes a compacted log
- **AND** `nous replay app.nxc --log run.log.compact` runs
- **THEN** every entry in the compacted log reports `replayed`

### Requirement: `nous attest` signs an artifact-plus-log pair for third-party audit

The CLI SHALL expose `nous attest --artifact <artifact> --log <log> --key <key>` that produces an attestation record containing the artifact's content hash, the log's content hash, the toolchain version, and a cryptographic signature. A verifier with the attestation and the public key MUST be able to confirm that the named artifact and log were present at attestation time without executing them.

#### Scenario: Attestation names artifact and log by content hash

- **WHEN** `nous attest` runs successfully
- **THEN** the attestation record contains the artifact's and log's content hashes
- **AND** the signature verifies under the paired public key

#### Scenario: Verification fails if artifact or log changes

- **WHEN** either the artifact or the log is modified after attestation
- **THEN** verification against the attestation fails

### Requirement: Run-log store format is fixed across conforming toolchains

The run-log store format SHALL be a single-file append-only format with a documented on-disk layout. Every conforming `nous run`, `nous replay`, `nous diff`, and `nous compact` MUST read and write the identical layout so that a log produced by one toolchain replays on another.

#### Scenario: Cross-toolchain replay succeeds

- **WHEN** a log produced by toolchain A is replayed by toolchain B against the same compiled artifact
- **THEN** every entry reports `replayed`
- **AND** the replay exits zero

### Requirement: `nous.toml` is the project manifest with a fixed, versioned schema

A Nous project SHALL be identified by a `nous.toml` at its root. The manifest schema MUST be fixed and versioned per `nous-edition`. An unknown top-level section MUST be a build error.

#### Scenario: Required sections populate the build

- **WHEN** a project's `nous.toml` populates `[project]` (`name`, `version`, `nous-edition`, `entry`), `[runtime]`, `[budgets.run]` and `[budgets.function]`, `[build]`, `[log]`, `[dependencies]`, and `[python]`
- **THEN** `nous build` reads the manifest and uses its values

#### Scenario: Unknown section is rejected

- **WHEN** the manifest contains a top-level section the schema does not define
- **THEN** `nous build` exits non-zero
- **AND** names the offending section

### Requirement: `nous.lock` pins every resolved dependency

`nous install` SHALL write a `nous.lock` file capturing, for every dependency in `[dependencies]`, its resolved version, resolved source (registry URL or git revision), and content hash. Every subsequent `nous build` and `nous install` MUST use the locked versions without re-resolving. `nous install --upgrade` MUST be the only path that re-resolves.

#### Scenario: Install writes the lockfile

- **WHEN** `nous install` runs against a manifest with dependencies
- **THEN** `nous.lock` lists every dependency with its resolved version, source, and content hash

#### Scenario: Build uses locked versions

- **WHEN** `nous build` runs with a lockfile present
- **THEN** the build resolves every dependency to the locked version
- **AND** fails if a locked content hash does not match the fetched source

### Requirement: `nous lint`, `nous test`, and `nous install` are first-class commands

The CLI SHALL expose `nous lint <source-root>` that invokes the determinism linter without building, `nous test <source-root>` that runs `@test`-decorated functions per the stdlib capability, and `nous install` that resolves and writes the lockfile. Each MUST support `--json` output per the machine-readable requirement below.

#### Scenario: `nous lint` exits non-zero on violation

- **WHEN** `nous lint src` is invoked on a source tree with an undeclared side-channel read
- **THEN** the command exits non-zero
- **AND** names each offending call site and rule id

#### Scenario: `nous test` runs decorated tests

- **WHEN** `nous test src` runs
- **THEN** every `@test`-decorated function is executed under its own run-log segment
- **AND** the command exits zero if and only if every test passes

### Requirement: `.nousignore` excludes paths from build, lint, and test

A `.nousignore` file at the project root SHALL exclude its listed paths from `nous build`, `nous lint`, and `nous test` discovery, using the same glob syntax as `.gitignore`. An excluded path MUST NOT appear in the source content hash recorded by the compiled artifact.

#### Scenario: Excluded path is ignored by discovery

- **WHEN** a `.nousignore` lists `tests/fixtures/*.bin`
- **THEN** `nous build`, `nous lint`, and `nous test` skip those paths
- **AND** the recorded source content hash excludes them

### Requirement: CLI commands expose machine-readable output

Every CLI command listed above SHALL accept a `--json` flag that emits a stable JSON representation of its result to standard output. The JSON schema for each command MUST be versioned so downstream automation can pin the schema it consumes.

#### Scenario: JSON output is stable and versioned

- **WHEN** a command is invoked with `--json`
- **THEN** standard output is valid JSON carrying a `schema_version` field
- **AND** the schema version follows semver
