# Spec Delta

## Purpose

Defines Nous's execution contract — how compiled artifacts run, how semantic calls **and Python side-channels** are logged and replayed, how determinism is enforced, how budgets and seeds interact, and how semantic exceptions surface — so that every conforming implementation produces the same observable behavior for the same compiled artifact and run log.

## ADDED Requirements

### Requirement: Every semantic call writes a run-log entry

For every semantic operation (a semantic `if`, a `judge`, a `fuzzy_match`, a semantic type check, an `extract`, a `classify`, a `satisfies`, an `ask_user`), the runtime SHALL write one entry to the run log with `kind=semantic` containing a stable `call_id`, a hash of the normalized inputs, the verdict or returned value, the provenance, the confidence, the model id, and the declared and consumed cost.

#### Scenario: Semantic operation produces one log entry

- **WHEN** a semantic operation executes
- **THEN** the runtime writes exactly one entry to the run log with `kind=semantic`
- **AND** the entry contains the call id, inputs hash, verdict, provenance, confidence, model id, and cost

#### Scenario: Structural check does not write to the run log

- **WHEN** a purely structural (Python) type check runs
- **THEN** no entry is written to the run log

### Requirement: Every recorded side-channel call writes a run-log entry

For every Python side-channel the runtime has installed a hook on per the `python-compat` capability (at minimum `time`, `random`, `secrets`, `uuid`, `os.urandom`, env reads, filesystem reads, network reads), the runtime SHALL write one entry to the run log with `kind=side_channel` containing a stable `call_id`, a hash of the call's arguments, the returned value (or its content hash for large payloads), and the declared cost.

#### Scenario: `time.time()` writes one side-channel entry

- **WHEN** a program calls `time.time()`
- **THEN** the runtime writes exactly one entry to the run log with `kind=side_channel`
- **AND** replay returns the recorded value without calling the clock

#### Scenario: Large payload stores a content hash

- **WHEN** a program reads a file larger than the configured inline threshold
- **THEN** the run-log entry stores the file content hash plus a side-store pointer
- **AND** replay reads the content from the side store

### Requirement: Replay short-circuits recorded calls to logged values

When the runtime is executed with a prior run log, it SHALL match each recorded call — semantic or side-channel — against the log by `call_id` and inputs hash, and MUST return the recorded value without re-invoking the source (model or Python stdlib). A mismatch between the current call and the log entry MUST be surfaced as a `ReplayDivergence` exception, not silently papered over.

#### Scenario: Matching call returns recorded verdict

- **WHEN** replay is active and a semantic call's `call_id` and inputs hash match a log entry
- **THEN** the runtime returns the recorded verdict
- **AND** does not invoke the model

#### Scenario: Divergent call raises ReplayDivergence

- **WHEN** replay is active and a semantic call's inputs hash does not match the recorded entry for that `call_id`
- **THEN** the runtime raises `ReplayDivergence`
- **AND** names the diverging call site and the differing inputs

### Requirement: Call ids are stable across runs and assigned at build time

Every recorded call's `call_id` SHALL be assigned by the compiler per the `compiler` capability. The runtime MUST use the compiler-assigned ids verbatim and MUST NOT synthesize ids at execution time. Two runs of the same compiled artifact MUST see the same `call_id` at every recorded call site.

#### Scenario: Same call site produces same id across runs

- **WHEN** the same program is executed twice with the same inputs
- **THEN** each semantic call produces the same `call_id` in both runs

#### Scenario: Different loop iterations produce distinct ids

- **WHEN** a semantic call runs inside a loop over two iterations
- **THEN** the two call occurrences have distinct `call_id` values

### Requirement: Seed and temperature are recorded but do not substitute for the log

The runtime SHALL record the seed and temperature used for every semantic call. A conforming implementation MUST NOT rely on seed and temperature alone for replay determinism — the run log is the source of truth. A program MAY declare a seed/temperature policy per function or per module; the runtime SHALL apply that policy.

#### Scenario: Seed and temperature are logged

- **WHEN** a semantic call executes
- **THEN** the run log entry includes the seed and temperature used

#### Scenario: Replay ignores seed/temperature when log is present

- **WHEN** replay is active and a log entry exists
- **THEN** the recorded verdict is returned
- **AND** the current seed/temperature policy is not consulted

### Requirement: Semantic exceptions are first-class types

The runtime SHALL raise `Refusal`, `LowConfidence`, `Hallucinated`, `ToolTimeout`, `BudgetExceeded`, and `ReplayDivergence` as concrete exception types that can be caught by name. Each exception MUST carry structured fields naming the call site, the responsible call id, and the reason.

#### Scenario: LowConfidence is catchable by name

- **WHEN** a semantic call returns a confidence below the declared threshold
- **THEN** the runtime raises `LowConfidence`
- **AND** the exception carries the call site, call id, and threshold

#### Scenario: ToolTimeout is distinct from Refusal

- **WHEN** a tool call exceeds its timeout
- **THEN** the runtime raises `ToolTimeout`
- **AND** does not raise `Refusal`

### Requirement: Budgets are enforced per call, per function, and per run

The runtime SHALL support budgets scoped per call, per function, and per run, in units of iterations, tokens, model-cost, and wall-clock time. Budgets MUST compose: a call budget cannot exceed its enclosing function's remaining budget, and a function budget cannot exceed the run's remaining budget. Exceeding any budget MUST raise `BudgetExceeded`.

#### Scenario: Call budget is enforced before enclosing function budget

- **WHEN** a semantic call would exceed its own declared budget
- **THEN** the runtime raises `BudgetExceeded` at that call site
- **AND** does not consume from the enclosing function's budget

#### Scenario: Run budget caps all function budgets

- **WHEN** the run's total budget is exhausted
- **THEN** the next semantic call raises `BudgetExceeded`
- **AND** names the run as the exhausted scope

### Requirement: Run logs support segmentation and compaction

The run log for a long-running actor SHALL be segmentable so the runtime can persist, load, and prune segments independently. A conforming implementation MUST provide a compaction operation that preserves replayable verdicts while discarding intermediate scratch. The `satisfies` stdlib primitive MAY publish a checkpoint that marks a valid compaction boundary.

#### Scenario: Compaction preserves replayable verdicts

- **WHEN** the runtime compacts a run log across a `satisfies` checkpoint
- **THEN** replay from any surviving segment reproduces the same verdicts as before compaction

#### Scenario: Segmentation does not re-call the model

- **WHEN** the runtime loads a segment that covers a semantic call
- **THEN** replay of that call uses the segment's verdict without invoking the model

### Requirement: Parallel dispatch preserves a deterministic ordering key

The runtime SHALL assign every parallel-dispatched task a deterministic ordering key derived from its source location and iteration index. Observable side effects (log entries, outbox messages, return assembly) MUST be reassembled under that key so replay reproduces the recorded order regardless of actual completion order.

#### Scenario: Parallel results reassemble in deterministic order

- **WHEN** a `parallel for` dispatches tasks that complete out of order
- **THEN** results are assembled in the order defined by the iteration index
- **AND** the run log records entries under that order
