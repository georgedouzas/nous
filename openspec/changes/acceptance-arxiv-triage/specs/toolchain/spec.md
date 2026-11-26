# Spec Delta

## Purpose

Pins the reference acceptance test bed `examples/arxiv-triage/` as a first-class toolchain deliverable and fixes the twelve gates the five v1 implementation changes must satisfy before their archive. The test bed is the external yardstick that proves the v1 surfaces compose; without it, five green PRs do not amount to a working language.

## ADDED Requirements

### Requirement: The reference toolchain ships an acceptance test bed at `examples/arxiv-triage/`

The reference toolchain SHALL ship the acceptance test bed `examples/arxiv-triage/` alongside its CLI binary. The test bed MUST contain a committed 50-abstract corpus, a ground-truth file, a reference Nous program, a golden run log, and a `GATES.md` document naming every acceptance gate with its measurable criterion and owning capability.

#### Scenario: Test bed files are present in a reference toolchain checkout

- **WHEN** a developer clones the Nous repo
- **THEN** `examples/arxiv-triage/` contains `corpus.json`, `truth.json`, `nous.toml`, `src/*.nous`, `tests/*.nous`, `tests/logs/golden.log`, and `GATES.md`
- **AND** `README.md` names the use case, the corpus, and the twelve gates

### Requirement: The acceptance test bed exercises every v1 primitive in a natural position

The reference Nous program in the test bed SHALL use `agent` with a parser-enforced docstring, at least one judged-mode `semantic type`, at least one `semantic if`, at least one `parallel for`, one exhaustive `match` over every tag of a tagged semantic type, and at least one `Answer[T]` unwrap. The program MUST compile under the v1 compiler surface without invoking any deferred construct.

#### Scenario: Every v1 primitive appears in the program

- **WHEN** a reviewer greps the test bed's `src/*.nous` for `agent `, `semantic type `, `semantic if `, `parallel for `, `match `, and `.value`
- **THEN** each pattern matches at least once
- **AND** no match appears for `semantic while`, `semantic for`, or `with wrapping`

### Requirement: The twelve acceptance gates are defined with measurable criteria

The `GATES.md` document SHALL define exactly twelve gates — G-build, G-run-fresh, G-agreement, G-replay-free, G-incremental, G-diff-clean, G-sidechannel, G-budget-enforcement, G-exhaustive, G-unwrap, G-pyright-plugin, G-debugpy — each with a measurable criterion, an owning v1 implementation change, and a shell command that evaluates it to pass or fail.

#### Scenario: Every gate carries a measurable criterion and an owner

- **WHEN** a reviewer reads `GATES.md`
- **THEN** each of the twelve gates has a one-sentence criterion, the name of its owning implementation change, and an evaluating shell command

#### Scenario: Running a gate command is binary

- **WHEN** the shell command for any one gate runs against a toolchain build
- **THEN** it exits zero on pass or non-zero on fail
- **AND** prints to standard output the criterion the gate evaluated

### Requirement: Each v1 implementation change is gated by its owned acceptance gates in CI

CI SHALL run the subset of acceptance gates owned by an implementation change on every PR to that change. A PR MUST NOT merge while any of its owned gates fails. Running the gate subset MUST NOT require editing the PR's branch.

#### Scenario: Owned gate failure blocks the implementation PR

- **WHEN** a PR to `implement-compiler-mvp` introduces a regression that fails `G-exhaustive`
- **THEN** CI reports the gate failure on the PR
- **AND** the PR cannot merge until the gate passes

#### Scenario: Non-owned gate failure does not block an unrelated PR

- **WHEN** a PR to `implement-tooling-overlays` is opened
- **THEN** CI runs only the gates that `implement-tooling-overlays` owns
- **AND** gates owned by other implementation changes do not run on this PR

### Requirement: Replay mode makes zero model calls against the golden log

When the acceptance test bed is run in replay mode against the committed golden log on an unchanged source tree, the reference runtime SHALL make zero model-adapter calls and incur zero USD cost. Any invocation of the model adapter under replay MUST be counted by the reference mock adapter and MUST cause the gate `G-replay-free` to fail.

#### Scenario: Replay against the golden log is free

- **WHEN** `nous run dist/app.nxc --input corpus.json --log tests/logs/golden.log --replay` runs
- **THEN** the mock adapter's invocation counter stays at zero
- **AND** the USD-cost counter in the written log is zero

### Requirement: Adding one abstract to the corpus triggers exactly N new model calls

When one new abstract is appended to `corpus.json` and the program is run in replay-then-record mode against the existing golden log, the number of new semantic model-adapter calls SHALL equal the static count of semantic call sites per abstract (N), measured by subtracting the prior semantic-entry count from the new log's semantic-entry count. Every other call MUST replay from the golden log.

#### Scenario: Incremental run costs only the new abstract

- **WHEN** one abstract is appended to the corpus and the program is rerun with replay-then-record against the golden log
- **THEN** the number of new semantic entries in the resulting log equals N × 1
- **AND** every prior abstract's entries replay from the golden log without model calls
