# Spec Delta

## Purpose

Pins the v1 reference implementation shape of the `runtime` capability: the Python package name and surface, the Answer envelope type, the run-log file format and per-entry fields, the model-adapter protocol, the strict-replay contract, and the judged-only narrowing of semantic checks. Builds on bootstrap's runtime spec without modifying any of its requirements; narrows those bootstrap requirements that v1 does not yet realize (side-channel recording, segmentation/compaction, validator/hybrid modes) via explicit scoped additions below. Anchored by bootstrap design decisions **D1** (replay-first execution) and **D8** (Python runtime package).

## ADDED Requirements

### Requirement: The v1 reference runtime ships as the `nous.runtime` Python 3.11+ package

The v1 reference runtime SHALL ship as the Python package `nous.runtime` requiring Python 3.11 or later per bootstrap D8. Emitted compiled modules import this package by that name. The package SHALL expose at its top level the public symbols `Answer`, `call`, `semantic_check`, `parallel_for`, `exhaustive_match`, `require_unwrap`, `load_call_ids`, `budget`, `requires`, and the six semantic exception classes plus `NousError`.

#### Scenario: Public symbols are importable from the top level

- **WHEN** a Python module writes `from nous.runtime import Answer, call, semantic_check, parallel_for, exhaustive_match, require_unwrap, load_call_ids, budget, requires, NousError`
- **THEN** the import succeeds without error

#### Scenario: Package rejects Python below 3.11

- **WHEN** the package is installed or imported on a Python 3.10 or older interpreter
- **THEN** installation or import fails
- **AND** the error names the required Python version floor

### Requirement: `Answer` is a NamedTuple of value, provenance, and confidence

The v1 runtime SHALL expose `nous.runtime.Answer` as a `typing.NamedTuple` with three fields in order: `value`, `provenance`, `confidence`. The `provenance` field SHALL record the call site, inputs hash, and model id. The `confidence` field SHALL be a float in `[0.0, 1.0]`. The shape matches bootstrap's `type-system` capability so that compiler-emitted `.pyi` stubs describe `Answer[T]` without renames.

#### Scenario: Answer carries value provenance and confidence in order

- **WHEN** a semantic call produces an answer
- **THEN** the returned object is an `Answer` named tuple with three fields in order: `value`, `provenance`, `confidence`
- **AND** `confidence` is a float between 0.0 and 1.0 inclusive

#### Scenario: Provenance names call site inputs and model

- **WHEN** an `Answer` instance is produced by the runtime
- **THEN** its `provenance` field records the call site, the inputs hash, and the model id used

### Requirement: `nous.runtime.call` dispatches every semantic call through the log layer

`nous.runtime.call(call_id, fn, *args, **kwargs)` SHALL be the sole entrypoint through which emitted Python invokes a semantic operation at runtime. In record mode it executes `fn` through the configured adapter, writes a `kind=semantic` log entry per bootstrap's runtime spec, and returns an `Answer`. In replay mode it short-circuits to the recorded verdict without invoking `fn`.

#### Scenario: Record mode writes one entry and returns an Answer

- **WHEN** `nous.runtime.call` runs in record mode
- **THEN** exactly one log entry with `kind="semantic"` is written for that `call_id`
- **AND** the returned value is an `Answer` named tuple

#### Scenario: Replay mode short-circuits without invoking fn

- **WHEN** `nous.runtime.call` runs in replay mode and the log contains a matching entry
- **THEN** the recorded verdict is returned
- **AND** `fn` is not invoked

### Requirement: `semantic_check` implements only judged mode in v1

The v1 `nous.runtime.semantic_check(call_id, type, *args)` SHALL implement the judged check path per bootstrap's `type-system` capability. It SHALL invoke the configured `ModelAdapter.judge` and write one `kind=semantic` log entry. Invocations whose declared mode is `validator` or `hybrid` SHALL raise `NotImplementedError` naming the deferred change. v1 narrows bootstrap's three-mode requirement to judged only.

#### Scenario: Judged check invokes the adapter and logs once

- **WHEN** `semantic_check` runs for a type declared with mode `judged`
- **THEN** `ModelAdapter.judge` is invoked exactly once
- **AND** one `kind="semantic"` entry is written to the run log

#### Scenario: Validator or hybrid mode raises NotImplementedError

- **WHEN** `semantic_check` runs for a type whose declared mode is `validator` or `hybrid`
- **THEN** the runtime raises `NotImplementedError`
- **AND** the message names the requested mode and the deferred implementation change

### Requirement: `parallel_for` uses a bounded worker pool with iteration-index ordering

`nous.runtime.parallel_for(call_id, iterable, body)` SHALL dispatch `body` across a bounded thread pool, tag each task with its iteration index, and reassemble results into a list indexed by that iteration order. Log entries written inside `body` SHALL record an `ancestry` key of `(parent_call_id, iteration_index)`. v1 realizes bootstrap's deterministic-ordering requirement over threads only; multiprocessing is out of scope.

#### Scenario: Results reassemble in iteration-index order

- **WHEN** `parallel_for` dispatches four tasks whose completion order differs from the iteration order
- **THEN** the returned list is indexed by iteration position
- **AND** the order matches the iterable's enumeration

#### Scenario: Nested log entries record ancestry

- **WHEN** a semantic call inside a `parallel_for` body writes a log entry
- **THEN** the entry's `ancestry` field names the parent `call_id` and the iteration index

### Requirement: `exhaustive_match` dispatches over tagged semantic types with a recorded verdict

`nous.runtime.exhaustive_match(call_id, subject, branches)` SHALL route `subject` to exactly one branch keyed by the subject's tagged semantic type. The routing decision SHALL be recorded as a `kind=semantic` log entry whose verdict is the chosen branch tag. A subject whose tag has no corresponding branch SHALL raise `Refusal` identifying the missing branch.

#### Scenario: Matched branch is logged and its result returned

- **WHEN** `exhaustive_match` routes a subject to a declared branch
- **THEN** one `kind="semantic"` log entry is written with the branch tag as its verdict
- **AND** the branch's returned value is returned to the caller

#### Scenario: Unhandled tag raises Refusal

- **WHEN** the subject's tag has no corresponding branch
- **THEN** the runtime raises `Refusal`
- **AND** the exception names the missing branch tag

### Requirement: `require_unwrap` enforces the Answer unwrap check at runtime

`nous.runtime.require_unwrap(answer, unwrap_call_id)` SHALL assert at runtime that `answer` is an `Answer` named tuple and that `unwrap_call_id` matches the compile-time unwrap site. It SHALL return `answer.value` on success. A non-`Answer` input, or an unwrap-site mismatch, SHALL raise `TypeError` naming the call site. This complements the compile-time unwrap-check in bootstrap's `language-core` at execution time.

#### Scenario: Well-formed Answer returns its value

- **WHEN** `require_unwrap` is passed an `Answer` named tuple and a matching `unwrap_call_id`
- **THEN** the `Answer`'s `value` field is returned

#### Scenario: Non-Answer input raises TypeError

- **WHEN** `require_unwrap` is passed a value that is not an `Answer` named tuple
- **THEN** the runtime raises `TypeError`
- **AND** the error message names the offending call site

### Requirement: `load_call_ids` reads the compiler's sidecar call-id map

`nous.runtime.load_call_ids(module_file)` SHALL read the sidecar `<module>.callids.json` emitted beside the compiled Python module and return the parsed mapping. The runtime SHALL use this mapping verbatim without synthesizing ids at execution time, satisfying bootstrap's "call-ids assigned at build time" requirement. A missing sidecar SHALL raise `FileNotFoundError` naming the expected path.

#### Scenario: Sidecar is read and returned

- **WHEN** `load_call_ids` is called with a module file whose `<module>.callids.json` exists
- **THEN** the parsed mapping from source call sites to `call_id` values is returned

#### Scenario: Missing sidecar raises FileNotFoundError

- **WHEN** `load_call_ids` is called and no sidecar is found beside the module file
- **THEN** `FileNotFoundError` is raised
- **AND** the message names the expected sidecar path

### Requirement: `@budget` and `@requires` attach declared policy to the enclosing function

`nous.runtime.budget(tokens=..., cost=..., time=...)` and `nous.runtime.requires(**policy)` SHALL be decorators that attach their declared values to the decorated function's runtime metadata. v1 SHALL enforce the `tokens` and `cost` fields of `@budget` through `ModelAdapter` results and raise `BudgetExceeded` on exhaustion. Wall-clock and iteration enforcement are deferred; the decorator surface is final.

#### Scenario: Token budget exhaustion raises BudgetExceeded

- **WHEN** a function decorated with `@budget(tokens=1000)` consumes more than 1000 tokens across its semantic calls
- **THEN** the runtime raises `BudgetExceeded`
- **AND** the exception carries the function name and the declared token ceiling

#### Scenario: Requires policy is readable from function metadata

- **WHEN** a function is decorated with `@requires(policy="redact-pii")`
- **THEN** the function's runtime metadata exposes the declared policy
- **AND** the metadata is readable without invoking the function

### Requirement: The v1 run log is a single append-only JSON-lines file

The v1 run log SHALL be written as a single JSON-lines file whose path is derived from the current run id. Each line SHALL be one JSON object representing one semantic log entry. The file SHALL be opened only in append mode during a run. v1 does not segment or compact logs; bootstrap's segmentation and compaction requirement is deferred to a later runtime change.

#### Scenario: Each semantic call appends one JSON line

- **WHEN** three semantic calls execute in one run
- **THEN** the run-log file contains exactly three JSON lines in call order

#### Scenario: No in-place rewrites occur during the run

- **WHEN** the runtime writes to the log during a run
- **THEN** the file is opened only in append mode
- **AND** no prior line is modified or deleted

### Requirement: Each v1 log entry carries the declared field set

Each semantic log entry in v1 SHALL carry exactly these fields: `call_id`, `kind="semantic"`, `inputs_hash`, `verdict`, `provenance`, `confidence`, `model_id`, `cost`, `t_start`, `ancestry`. Missing or additional fields SHALL cause the reader to reject the log on load. Entries for which `ancestry` is undefined SHALL record it as `null` rather than omit the key.

#### Scenario: Entry carries every required field

- **WHEN** a semantic call writes its log entry
- **THEN** the JSON line contains the keys `call_id`, `kind`, `inputs_hash`, `verdict`, `provenance`, `confidence`, `model_id`, `cost`, `t_start`, and `ancestry`

#### Scenario: Missing field rejects the log on load

- **WHEN** replay loads a log whose first entry omits `inputs_hash`
- **THEN** the loader raises a schema error
- **AND** names the offending line number and the missing key

### Requirement: Replay is strict and raises ReplayDivergence at the first mismatch

In replay mode the v1 runtime SHALL match each semantic call against the loaded log by `call_id` under its ancestry key. A missing entry, an `inputs_hash` mismatch, or a `call_id` reached out of the expected ancestry sequence SHALL raise `ReplayDivergence` at that call site. v1 provides no fall-through-to-live mode; bootstrap's "mismatch is not silently papered over" requirement is enforced strictly.

#### Scenario: Inputs hash mismatch raises ReplayDivergence

- **WHEN** replay reaches a `call_id` whose current `inputs_hash` differs from the logged entry
- **THEN** the runtime raises `ReplayDivergence`
- **AND** the exception names the call site and the differing hash values

#### Scenario: Missing log entry raises ReplayDivergence

- **WHEN** replay reaches a `call_id` for which the loaded log has no entry under its ancestry key
- **THEN** `ReplayDivergence` is raised
- **AND** the exception names the missing `call_id`

### Requirement: Semantic exceptions share a common NousError base

The six v1 semantic exception classes — `Refusal`, `LowConfidence`, `Hallucinated`, `ToolTimeout`, `BudgetExceeded`, `ReplayDivergence` — SHALL derive from a common `nous.runtime.NousError(Exception)` base. Each SHALL carry `call_id`, `call_site`, and `reason` as named attributes on the instance, satisfying bootstrap's structured-field requirement for semantic exceptions.

#### Scenario: Catching NousError catches every semantic exception

- **WHEN** a block uses `except NousError`
- **THEN** raising any of `Refusal`, `LowConfidence`, `Hallucinated`, `ToolTimeout`, `BudgetExceeded`, or `ReplayDivergence` enters the handler

#### Scenario: Instances expose structured fields

- **WHEN** any v1 semantic exception is raised
- **THEN** the instance exposes `call_id`, `call_site`, and `reason` as readable attributes

### Requirement: `ModelAdapter` is a typing.Protocol with a judge method and one reference stub

`nous.runtime.adapters.ModelAdapter` SHALL be a `typing.Protocol` declaring `judge(prompt, inputs, config) -> AdapterResult`, where `AdapterResult` is a named tuple carrying `verdict`, `confidence`, `provenance`, `model_id`, and `cost`. Any object whose structural shape matches the protocol SHALL be usable as the configured adapter. v1 ships one reference adapter stub, Anthropic-shaped, under `nous.runtime.adapters.anthropic`.

#### Scenario: Structural match passes as the adapter

- **WHEN** a class defines `judge` with the declared signature
- **THEN** an instance is accepted as the configured adapter
- **AND** no explicit subclass registration is required

#### Scenario: Reference stub is importable

- **WHEN** a test imports `nous.runtime.adapters.anthropic`
- **THEN** the module exposes an Anthropic-shaped adapter stub implementing the protocol

### Requirement: Side-channel recording is deferred and v1 writes only semantic entries

v1 SHALL NOT install hooks on Python side channels (`time`, `random`, `secrets`, `uuid`, `os.urandom`, env, filesystem, network). Every entry written by v1 SHALL carry `kind="semantic"`; v1 writes no `kind="side_channel"` entries. Bootstrap's "every recorded side-channel call writes a run-log entry" requirement is narrowed in v1 to semantic calls only; a future `implement-python-compat-hooks` change lands side-channel recording.

#### Scenario: `time.time` is not recorded in v1

- **WHEN** a program under v1 calls `time.time()` outside a semantic call
- **THEN** no log entry is written
- **AND** the live clock value is returned

#### Scenario: Every v1 log entry has `kind="semantic"`

- **WHEN** v1 completes a run
- **THEN** every entry in the run log carries `kind="semantic"`
- **AND** no entry carries `kind="side_channel"`
