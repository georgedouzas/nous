# Spec Delta

## Purpose

Defines the surface syntax Nous adds **on top of Python** — `agent`, `semantic type`, semantic `if` / `while` / `for`, `parallel for`, exhaustive `match` on tagged types, and the `Answer[T]` unwrap-check — along with the file extension and decorator surface that identify a Nous program. Plain Python constructs pass through unchanged; this capability specifies only the additions.

## ADDED Requirements

### Requirement: Source files use the `.nous` extension

A Nous source file SHALL have the `.nous` extension. The file content is a Python superset: any valid Python 3.11+ module is a valid Nous source, modulo the reject-list in the `python-compat` capability. A file without a `.nous` extension is not a Nous source and MUST be rejected by the compiler.

#### Scenario: Valid source file is accepted

- **WHEN** the compiler is given a file `foo.nous`
- **THEN** it treats the file as a Nous source compiled against the project's `nous.toml`

#### Scenario: File with wrong extension is rejected

- **WHEN** the compiler is given a file `foo.py` or `foo.txt`
- **THEN** it refuses to compile the file
- **AND** names the expected `.nous` extension

### Requirement: `agent` declares an agent class with parser-enforced structure

An `agent Name:` declaration SHALL introduce an agent class whose `__init__` first statement MUST be a string literal — the system prompt. Instance attributes assigned on `self` in `__init__` are long-lived memory. Methods are skills executed under the system prompt established at construction. The compiler MUST reject inheritance from an `agent` class and MUST reject an `agent` declaration whose `__init__` first statement is not a string literal.

#### Scenario: Agent declaration with system-prompt docstring is accepted

- **WHEN** a source declares `agent Support: def __init__(self): "you help users"`
- **THEN** compilation succeeds
- **AND** the emitted Python is a `@nous.runtime.agent` class with the docstring preserved

#### Scenario: Missing system-prompt docstring is rejected

- **WHEN** an `agent` class's `__init__` does not begin with a string-literal statement
- **THEN** `nous build` exits non-zero
- **AND** names the agent declaration and the required first statement

#### Scenario: Inheritance from an agent class is rejected

- **WHEN** a source writes `class Subclass(SomeAgent):` or `agent Subclass(SomeAgent):`
- **THEN** `nous build` exits non-zero
- **AND** names the inheritance edge

### Requirement: `semantic type` declares a validator-, judged-, or hybrid-mode type

A `semantic type Name mode=<validator|judged|hybrid>:` declaration SHALL introduce a semantic type per the type-system capability. The declaration MUST include a `normalize` function and, depending on the mode, a `validate` or `check` function; the compiler MUST reject a `semantic type` missing a required component. A `semantic type` MAY be tagged as `Name[Tag1 | Tag2 | ...]`; each tag becomes part of the type's identity.

#### Scenario: Validator-mode semantic type is declared

- **WHEN** a module declares `semantic type Email mode=validator:` with `normalize` and `validate`
- **THEN** compilation succeeds
- **AND** the emitted Python registers the type with `nous.runtime` under its stable identity

#### Scenario: Semantic type missing `normalize` is rejected

- **WHEN** a `semantic type` declaration omits `normalize`
- **THEN** `nous build` exits non-zero
- **AND** names the type and the missing component

### Requirement: Semantic `if` branches on a model-evaluated condition

A conditional expression whose condition is a semantic predicate (a `judge(...)` call, a semantic type check, or any expression whose static type is `Answer[bool]`) SHALL compile to a recorded branch. The compiler MUST attach a stable call-id to the branch point. The emitted Python MUST route the verdict through the runtime so it is written to the run log and replayed from it per the runtime capability.

#### Scenario: Semantic branch produces a run-log entry

- **WHEN** a program contains `if judge("tone is hostile", msg): A else: B`
- **AND** the program runs for the first time
- **THEN** the chosen arm is selected by the model-produced verdict
- **AND** the verdict is written to the run log under the branch's stable call-id

#### Scenario: Plain-bool `if` is not recorded

- **WHEN** an `if` condition has static type `bool` (not `Answer[bool]`)
- **THEN** the emitted Python uses an ordinary Python `if`
- **AND** no run-log entry is produced

### Requirement: Semantic `while` is bounded by a goal predicate and a budget

A `while not satisfies(goal, state): body` loop SHALL compile to a recorded loop whose iteration count is bounded by the declared budget on the enclosing function. The compiler MUST reject a semantic `while` without an enclosing `@budget`. Budget exhaustion MUST surface as `BudgetExceeded` at runtime.

#### Scenario: Goal is satisfied

- **WHEN** `satisfies("issue resolved", state)` returns `True` on iteration N
- **THEN** the loop terminates after iteration N
- **AND** no further `satisfies` call is made

#### Scenario: Semantic while without @budget is rejected

- **WHEN** a semantic `while not satisfies(...)` loop has no enclosing `@budget`
- **THEN** `nous build` exits non-zero
- **AND** names the loop and the missing budget

### Requirement: Semantic `for` iterates over a fuzzy match with recorded order

A `for item in fuzzy_match(query, source): body` loop SHALL yield the items the semantic layer matches, in the order the match returns. The compiler MUST attach a stable call-id to the match site. The ordered match MUST be written to the run log so replay yields the same items in the same order without re-calling the match.

#### Scenario: Fuzzy match yields items in recorded order

- **WHEN** the program executes `for doc in fuzzy_match("vendor contract", inbox):`
- **THEN** the loop iterates over each matched `doc` in the order returned by the match
- **AND** the ordered match is written to the run log

### Requirement: `parallel for` dispatches concurrently with deterministic ordering

A `parallel for item in iterable: body` SHALL compile to a concurrent dispatch where observable side effects (log entries, outbox messages, return values) are reassembled in the iteration order derived from `iterable`'s enumeration. The compiler MUST reject a `parallel for` whose body writes to a name shared with an outer scope.

#### Scenario: Parallel loop dispatches concurrently

- **WHEN** a program executes `parallel for file in repo.files("*.py"): work(file)`
- **THEN** `work(file)` executions run concurrently
- **AND** each file is processed exactly once

#### Scenario: Shared-write body is rejected

- **WHEN** a `parallel for` body writes to a name declared in an enclosing scope
- **THEN** `nous build` exits non-zero
- **AND** names the offending write and variable

### Requirement: `match` performs exhaustive pattern matching on tagged types

A `match value: case <pattern>: ...` expression SHALL dispatch on `value`. Where `value`'s static type is a closed tagged type (a `semantic type Name[A | B | C]` or a `typing.Literal[...]` union), the compiler MUST reject a `match` that does not cover every tag and has no catch-all `case _:`. Where `value`'s static type is open, the compiler MAY NOT enforce exhaustiveness.

#### Scenario: Exhaustive match on tagged type is accepted

- **WHEN** code writes `match tone: case Positive: a(); case Neutral: b(); case Negative: c()`
- **AND** `tone: Sentiment[Positive | Neutral | Negative]`
- **THEN** compilation succeeds

#### Scenario: Non-exhaustive match on tagged type is rejected

- **WHEN** a `match` on a closed tagged type omits a tag and has no `case _`
- **THEN** `nous build` exits non-zero
- **AND** names the missing tag

### Requirement: The compiler enforces `Answer[T]` unwrap-check

Reading `.value` on an `Answer[T]` outside a `match answer: case Answer(value=v, ...):` destructuring or an explicit `answer.unwrap()` call SHALL be a build error. The compiler MUST reject any such access with a one-line remediation naming the required unwrap form.

#### Scenario: Direct `.value` access is rejected

- **WHEN** source code writes `x = answer.value` where `answer: Answer[T]`
- **THEN** `nous build` exits non-zero
- **AND** names the required unwrap form

#### Scenario: `match`-destructured value is accepted

- **WHEN** source code writes `match answer: case Answer(value=v, ...): use(v)`
- **THEN** compilation succeeds

### Requirement: Built-in decorators attach declared policies

The Nous surface SHALL recognize at least `@budget(...)`, `@requires(policy=...)`, `@test(...)`, and `@fixture` as compiler-known decorators. Each MUST attach policy metadata inspectable from the compiled artifact and from pyright-visible `.pyi` stubs. User-declared decorators MAY also appear; they are not compiler-known and do not attach policy metadata.

#### Scenario: `@budget` is inspectable without invocation

- **WHEN** a method is decorated `@budget(tokens=30_000, iterations=6)`
- **THEN** the compiled artifact exposes that budget on the method
- **AND** the `.pyi` stub surfaces the budget to pyright

### Requirement: Modules keep Python's import system and add skill-pack metadata

Nous SHALL use Python's existing import system without replacement. A module intended to be used as a skill pack SHALL declare its exported tools, their declared costs, and their declared permissions via a `__nous_skill_pack__` module-level dict. An importing module MUST see those declarations at import time.

#### Scenario: Skill pack declaration is honored at import

- **WHEN** a module declares `__nous_skill_pack__ = { "tools": {...}, "costs": {...}, "permissions": {...} }`
- **AND** another module imports it
- **THEN** the importing module sees the tool list, cost annotations, and permission requirements at import time
