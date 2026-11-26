# Spec Delta

## Purpose

Defines the first set of Nous standard-library primitives — `judge`, `satisfies`, `fuzzy_match`, `ask_user`, `extract`, `classify`, `revise`, `summarize` — exposed under the `nous.std` namespace as ordinary Python imports whose call sites the compiler recognizes to attach stable call-ids and route verdicts through the runtime's log/replay contract.

## ADDED Requirements

### Requirement: `judge` returns a boolean verdict for a natural-language predicate

`judge(predicate: str, subject) -> Answer[bool]` SHALL evaluate the predicate against the subject via the semantic layer and return an `Answer[bool]`. The call MUST produce a run-log entry per the runtime contract. The function's declared cost MUST be inspectable without invoking it.

#### Scenario: judge returns a boolean verdict

- **WHEN** code calls `judge("tone is hostile", msg)`
- **THEN** the call returns `Answer[bool]` with a verdict, provenance, and confidence
- **AND** writes one entry to the run log

#### Scenario: judge cost is inspectable before invocation

- **WHEN** code inspects the cost of a prospective `judge` call
- **THEN** the declared cost is returned
- **AND** no model call is made

### Requirement: `satisfies` tests whether a state meets a goal and MAY publish a checkpoint

`satisfies(goal: str, state) -> Answer[bool]` SHALL evaluate whether `state` meets `goal`. The call MAY publish a run-log checkpoint when it returns `True`; when a checkpoint is published, the runtime MUST treat it as a valid compaction boundary per the runtime capability.

#### Scenario: satisfies returns True and publishes a checkpoint

- **WHEN** `satisfies("issue resolved", state)` returns `True`
- **AND** the call declares `checkpoint=True`
- **THEN** the run log records a checkpoint at that call id

#### Scenario: satisfies returns False and does not publish a checkpoint

- **WHEN** `satisfies(...)` returns `False`
- **THEN** no checkpoint is published

### Requirement: `fuzzy_match` yields matched items in a deterministic order

`fuzzy_match(query: str, source) -> Iterable[Answer[T]]` SHALL return an iterable of matched items with their provenance and confidence. The order of the returned items SHALL be deterministic for a given `(query, source_snapshot)`. The ordered match MUST be recorded in the run log so replay yields the same order.

#### Scenario: fuzzy_match yields deterministic order

- **WHEN** `fuzzy_match("vendor contract", inbox)` is called twice against the same inbox snapshot
- **THEN** both calls yield the same ordered sequence of items

#### Scenario: fuzzy_match order is replayable

- **WHEN** replay is active for a prior `fuzzy_match` call
- **THEN** the yielded order matches the recorded order
- **AND** the match is not re-executed against the source

### Requirement: `ask_user` suspends the program until an answer is provided

`ask_user(question: str) -> Answer[str]` SHALL suspend the program until a human (or a configured substitute I/O channel) provides an answer. The call MUST produce a run-log entry carrying the question, the received answer, and the channel id. Replay MUST return the recorded answer without suspending again.

#### Scenario: ask_user suspends and resumes with a recorded answer

- **WHEN** `ask_user(q)` is called in a fresh run
- **THEN** the program suspends until the configured channel delivers an answer
- **AND** the answer is recorded in the run log with the channel id

#### Scenario: Replay returns the recorded answer without suspending

- **WHEN** replay is active and the run log has a recorded `ask_user` answer
- **THEN** the call returns the recorded answer immediately
- **AND** does not open the I/O channel

### Requirement: `extract` returns a value of the requested semantic or structural type

`extract(source, into: Type[T]) -> Answer[T]` SHALL return a value typed as `T`. The returned value MUST pass the declared check for `T` (structural shape, validator, judged, or hybrid). If the check fails, the call MUST raise `LowConfidence` or `Hallucinated` rather than returning a malformed value.

#### Scenario: Extract returns a value that passes T's check

- **WHEN** `extract(doc, into=list[Clause])` returns a value
- **THEN** the value conforms structurally to `list[Clause]`
- **AND** every element passes the `Clause` type check

#### Scenario: Extract raises LowConfidence when check fails

- **WHEN** `extract` cannot produce a value that passes T's check within its retry policy
- **THEN** the runtime raises `LowConfidence`
- **AND** names the call site and the type T

### Requirement: `classify` returns a tagged semantic type

`classify(subject, into: Type[Tagged[K]]) -> Answer[Tagged[K]]` SHALL return an `Answer` of a tagged semantic type whose tag is drawn from the declared set `K`. The returned tag MUST be one of the declared tags; a model-returned tag outside `K` MUST raise `Hallucinated`.

#### Scenario: classify returns a declared tag

- **WHEN** `classify(comment, into=Sentiment[Positive|Neutral|Negative])` runs
- **THEN** the returned value's tag is one of `Positive`, `Neutral`, or `Negative`

#### Scenario: Out-of-range tag raises Hallucinated

- **WHEN** the model returns a tag not in the declared set
- **THEN** the runtime raises `Hallucinated`
- **AND** names the received tag and the declared set

### Requirement: `revise` updates a draft toward a goal and preserves provenance

`revise(draft: Answer[T], toward: str, sources: Iterable[Source]=...) -> Answer[T]` SHALL return a revised `Answer[T]` whose provenance MUST include both the original draft's provenance and the sources used in the revision.

#### Scenario: Revise preserves and extends provenance

- **WHEN** `revise(draft, toward="answer is grounded", sources=sources)` returns a new draft
- **THEN** the new draft's provenance includes the prior draft's provenance
- **AND** includes every source that contributed to the revision

### Requirement: `summarize` returns a typed summary with provenance over inputs

`summarize(subject, into: Type[T]=str) -> Answer[T]` SHALL return a typed summary of `subject`. The returned value's provenance MUST point back to the summarized inputs so that downstream consumers can audit what was summarized.

#### Scenario: Summarize provenance covers its inputs

- **WHEN** `summarize(conversation_log)` returns a summary
- **THEN** the summary's provenance names the conversation log by call id and content hash

### Requirement: `nous.std.test` exposes `@test`, `@fixture`, and `expect`

The standard library SHALL provide a `nous.std.test` module containing: `@test` to mark a function as a test case (compatible with pytest collection), `@fixture` to mark a function as a reusable input, and `expect(predicate)` to assert a condition. A test function MUST run under its own run-log segment. `@test(replay=<path>)` MUST execute the test under replay against the named log and fail if any entry does not report `replayed`.

#### Scenario: `@test` runs a test under its own run-log segment

- **WHEN** a module declares `@test def t(): expect(x == y)`
- **AND** the test runner executes it
- **THEN** the test runs and `expect` fails the test on a false predicate
- **AND** the run log for the test is written to a dedicated segment

#### Scenario: `@test(replay=...)` fails on divergence

- **WHEN** a test decorated `@test(replay="tests/logs/golden.log")` runs against a changed program
- **AND** at least one entry in the log reports `diverged` or `missing`
- **THEN** the test fails
- **AND** names each non-`replayed` entry

### Requirement: `@fixture` produces a reusable input to tests

A function decorated `@fixture` SHALL be callable from a `@test` function as a declared input. Multiple tests referencing the same fixture in one run MUST receive equivalent values; the test runner MAY cache fixture results within a run.

#### Scenario: Fixture is reused across tests

- **WHEN** two tests declare the same `@fixture` as an input
- **THEN** both tests receive values produced by that fixture
- **AND** the fixture is invoked at most once per run when its arguments match

### Requirement: Stdlib primitives are importable under `nous.std`

Stdlib primitives SHALL be available under the Python module path `nous.std`, with each primitive imported as `from nous.std import judge, satisfies, fuzzy_match, ask_user, extract, classify, revise, summarize`. Every primitive MUST declare its cost and its required permissions; permissions MUST be inspectable without invoking the primitive.

#### Scenario: Stdlib is importable under nous.std

- **WHEN** a program writes `from nous.std import judge`
- **THEN** the import succeeds
- **AND** the imported symbol exposes its cost and permissions metadata

#### Scenario: Permission inspection does not invoke the primitive

- **WHEN** code inspects the permissions of an imported primitive
- **THEN** the declared permissions are returned without executing the primitive

### Requirement: The compiler recognizes stdlib call sites for recording

The compiler SHALL recognize calls to `nous.std` primitives at compile time and MUST attach a stable call-id to each site per the `compiler` capability. The emitted Python MUST route the call through the runtime so every invocation produces a `kind=semantic` log entry. Shadowing a primitive (for example, `judge = lambda: ...`) MUST be rejected by the compiler.

#### Scenario: Recognized call site is routed through the runtime

- **WHEN** a module imports `from nous.std import judge` and calls `judge("...", subject)`
- **THEN** the emitted Python wraps the call through `nous.runtime` with a compile-assigned `call_id`

#### Scenario: Shadowing a primitive is rejected

- **WHEN** a module imports a primitive and then rebinds its name in the same scope
- **THEN** `nous build` exits non-zero
- **AND** names the shadowed primitive
