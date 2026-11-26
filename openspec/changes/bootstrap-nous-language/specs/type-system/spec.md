# Spec Delta

## Purpose

Defines Nous's dual type system — Python's existing structural types (via pydantic/dataclass/typing, unchanged) plus native **semantic types** whose membership is decided by a validator or a model call, plus the `Answer[T]` provenance+confidence envelope every semantically-produced value rides in.

## ADDED Requirements

### Requirement: Structural types are Python's, unchanged

Structural typing in Nous SHALL use Python's existing type ecosystem: `typing.*`, `pydantic.BaseModel`, `dataclasses.dataclass`, plain classes, `typing.TypedDict`, `typing.Literal`, `typing.Union`, and `typing.Generic`. The Nous compiler MUST NOT introduce a parallel structural-type system. A shape mismatch MUST surface through the Python type checker (pyright/pylance) at static-check time, and MUST raise a `TypeError` at runtime per Python's own semantics.

#### Scenario: Pydantic model is a structural type

- **WHEN** a Nous module declares `class Ticket(pydantic.BaseModel): id: str; body: str`
- **THEN** the emitted Python contains the same declaration
- **AND** pyright type-checks the model against its usages without Nous-specific handling

#### Scenario: `typing.Literal` is a structural type

- **WHEN** a parameter is typed `typing.Literal["free", "pro", "enterprise"]`
- **THEN** structural checking uses Python's existing semantics
- **AND** passing an out-of-set value surfaces as a pyright error at static time

### Requirement: Semantic types declare their check mode

Every semantic type (for example `Email`, `Sentiment<Negative>`, `SafeSQL`) SHALL declare one of three check modes: `validator`, `judged`, or `hybrid`. The declaration MUST be visible at the type's definition site. A caller MUST be able to inspect the mode of any semantic type without executing its check.

#### Scenario: Validator-mode type uses a declared validator

- **WHEN** a semantic type declares check mode `validator`
- **AND** a value is assigned to that type
- **THEN** the runtime invokes the declared validator function
- **AND** does not call the model

#### Scenario: Judged-mode type calls the semantic layer

- **WHEN** a semantic type declares check mode `judged`
- **AND** a value is assigned to that type
- **THEN** the runtime invokes a `judge` call against the type's predicate
- **AND** records the verdict in the run log

#### Scenario: Hybrid-mode type runs validator before judge

- **WHEN** a semantic type declares check mode `hybrid`
- **AND** a value is assigned to that type
- **THEN** the validator runs first
- **AND** the judge runs only if the validator passes

### Requirement: Semantic types declare a normalization function

Every semantic type SHALL declare a normalization function that maps a raw value to a canonical representation. The normalization function MUST be pure and deterministic. The semantic check MUST operate on the normalized value. A type without a declared normalization function MUST be rejected by the compiler.

#### Scenario: Normalization canonicalizes input before check

- **WHEN** a value `"USER@Example.com "` is assigned to `Email`
- **AND** `Email`'s normalization lowercases and trims
- **THEN** the check operates on `"user@example.com"`

#### Scenario: Missing normalization function is rejected

- **WHEN** a module declares a semantic type without a normalization function
- **THEN** `nous build` exits non-zero
- **AND** names the type that is missing normalization

### Requirement: Semantic checks are memoized on `(type, normalized-value-hash, model-id)`

The result of a semantic check SHALL be memoized under the key `(type, hash(normalized_value), model_id)`. A subsequent check with the same key MUST return the memoized verdict without invoking the model or validator. The memo MUST be included in the run log so replay sees the same hit/miss pattern.

#### Scenario: Repeated check hits the memo

- **WHEN** the same normalized value is assigned to the same semantic type twice in one run
- **THEN** the second assignment reuses the first assignment's verdict
- **AND** no second semantic-layer call is made

#### Scenario: Different model id misses the memo

- **WHEN** the same value is assigned to the same semantic type under a different model id
- **THEN** the runtime performs a fresh check for that model id

### Requirement: `Answer[T]` carries a provenance and confidence envelope

Every value produced by a semantic operation SHALL be wrapped in `Answer[T]` carrying the value, its provenance (the call site and inputs that produced it), and its confidence. `Answer[T]` is a Nous-native generic whose instances are visible to Python tools as pydantic-compatible records via the compiler's `.pyi` emission. Direct `.value` access MUST be rejected by the compiler per the language-core capability's unwrap-check.

#### Scenario: Envelope wraps a semantic return

- **WHEN** a `judge` or `extract` call returns a value
- **THEN** the value is wrapped as `Answer[T]` with provenance and confidence recorded

#### Scenario: `Answer[T]` is pydantic-visible via `.pyi`

- **WHEN** pyright consumes the compiler-emitted `.pyi` stubs
- **THEN** `Answer[T]` appears as a generic pydantic-compatible record with `value`, `provenance`, `confidence`

### Requirement: Semantic types compose with generics via tag parameters

A semantic type MAY be parameterized by a tag value (for example `Sentiment<Negative>`, `Risk[High]`). The tag SHALL be part of the type's identity for memoization and type equality. Two uses of the same semantic type with different tags MUST be distinct types.

#### Scenario: Tag participates in type identity

- **WHEN** a value is assigned to `Sentiment<Negative>` and then to `Sentiment<Positive>`
- **THEN** the two assignments produce separate memo entries
- **AND** `Sentiment<Negative>` is not assignable to `Sentiment<Positive>`

### Requirement: Cost of a check is observable at the call site

The runtime SHALL make the declared cost of every semantic check observable at the assignment site before the check runs. A caller MUST be able to inspect the cost of a type assignment without executing it, so budgets can be enforced before the check.

#### Scenario: Cost inspection returns declared cost

- **WHEN** code inspects the cost of assigning a value to a semantic type
- **THEN** the runtime returns the declared cost of the type's check in the current mode
- **AND** no semantic-layer call is made during the inspection
