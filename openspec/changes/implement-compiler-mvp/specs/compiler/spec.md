# Spec Delta

## Purpose

Adds v1 reference-implementation requirements to the `compiler` capability declared by [`bootstrap-nous-language`](../../../bootstrap-nous-language/specs/compiler/spec.md). These requirements NARROW the bootstrap behavioral contract where v1 ships a reduced surface, FIX the concrete on-disk shapes later changes will consume, and name the surface pieces v1 defers. Bootstrap-level requirements remain in force; this delta only adds v1-specific obligations that compose with them.

## ADDED Requirements

### Requirement: The v1 compiler is built on `ruff_python_parser`

The v1 reference compiler SHALL be a single Rust binary that extends Astral's `ruff_python_parser` crate per bootstrap [design decision D8](../../../bootstrap-nous-language/design.md). The binary MUST reuse the ruff parser's Python 3.11 grammar for all Python constructs and extend it only where Nous adds surface syntax. The binary MUST reuse ruff's AST data model for every node that is already plain Python.

#### Scenario: Pure-Python node is parsed by the ruff grammar

- **WHEN** a `.nous` source contains a plain-Python statement such as `x = 1 + 2`
- **THEN** the v1 compiler parses it using the ruff grammar
- **AND** the resulting AST node is a ruff-crate AST node, unchanged

#### Scenario: Nous-added node extends the ruff grammar

- **WHEN** a `.nous` source contains `agent Support:` or `parallel for x in xs:`
- **THEN** the v1 compiler parses it via an extension to the ruff grammar
- **AND** the resulting AST node is a Nous-specific node wrapping ruff AST children where applicable

### Requirement: The v1 accepted surface is a named subset

The v1 compiler SHALL accept, in addition to plain Python 3.11, only the following Nous additions: `agent Name:` class form; `semantic type` in **judged mode only**; `semantic if <subject> is <SemanticType>(args):` with an else branch; `parallel for <var> in <iter>:`; exhaustive `match` on a tagged semantic type; and `Answer[T]` `.value` unwrap-check at every access site. Any other bootstrap-declared surface MUST fail the build per the deferred-surface requirement below.

#### Scenario: `agent` with system-prompt docstring is accepted

- **WHEN** a source declares `agent Support:\n    def __init__(self):\n        "you help users"`
- **THEN** the v1 compiler accepts the declaration
- **AND** emits a `@nous.runtime.agent` class with the docstring preserved verbatim

#### Scenario: Judged-mode semantic type is accepted

- **WHEN** a source declares `semantic type Toxic(text: str) checked by:\n    judged: "the text is toxic"`
- **THEN** the v1 compiler accepts the declaration
- **AND** emits registration against `nous.runtime` naming the judged predicate

#### Scenario: Semantic `if` with else is accepted

- **WHEN** a source writes `semantic if msg is Toxic():\n    block()\nelse:\n    allow()`
- **THEN** the v1 compiler accepts the branch
- **AND** emits the branch through `nous.runtime.semantic_branch(...)` with a compile-time-constant call-id

#### Scenario: `parallel for` is accepted

- **WHEN** a source writes `parallel for file in repo.files("*.py"):\n    work(file)`
- **THEN** the v1 compiler accepts the loop
- **AND** emits dispatch through `nous.runtime.parallel_for(...)`

#### Scenario: Exhaustive match on tagged semantic type is accepted

- **WHEN** a source matches a `Sentiment[Positive | Neutral | Negative]` value with all three arms present
- **THEN** the v1 compiler accepts the match
- **AND** the emitted Python preserves the match-case structure

### Requirement: Out-of-v1-scope surface is refused with a named deferral

The v1 compiler SHALL refuse the following bootstrap-declared surface and MUST surface each refusal with a dedicated rule id and a successor-change name: hybrid-mode and validator-mode `semantic type`; semantic `while`; semantic `for`; `from python import X with wrapping(...)`. Refusals MUST follow the same CLI error format as reject-list violations.

#### Scenario: Validator-mode semantic type is deferred

- **WHEN** a source declares a semantic type whose mode is `validator`
- **THEN** `nous build` exits non-zero
- **AND** the error names a v1-deferral rule id and the successor change that will land validator mode

#### Scenario: Semantic `while` is deferred

- **WHEN** a source contains `while not satisfies(goal, state):` under a semantic-while form
- **THEN** `nous build` exits non-zero
- **AND** the error names a v1-deferral rule id and the successor change that will land semantic `while`

#### Scenario: `with wrapping(...)` import is deferred

- **WHEN** a source contains `from python import X with wrapping(...)`
- **THEN** `nous build` exits non-zero
- **AND** the error names a v1-deferral rule id and the successor change that will land declared Python-import wrappings

### Requirement: Elaboration targets plain Python 3.11

The v1 compiler SHALL emit, for every accepted `.nous` source, a plain Python 3.11 module that imports from `nous.runtime` and runs under CPython 3.11+. The emitted module MUST contain no syntax that fails `python3.11 -m py_compile`. The emitted module MUST import only `nous.runtime` symbols documented by the elaboration mapping; no undocumented runtime symbol MAY appear.

#### Scenario: Emitted module parses under CPython 3.11

- **WHEN** the v1 compiler emits `foo.py` from `foo.nous`
- **THEN** running `python3.11 -m py_compile foo.py` exits zero

#### Scenario: Emitted module imports only documented runtime symbols

- **WHEN** the v1 compiler emits a module
- **THEN** every `from nous.runtime import <name>` names a symbol listed in the elaboration mapping

### Requirement: Call-ids derive from `(module path, structural path)`

The v1 compiler SHALL compute each semantic call site's `call_id` as a deterministic function of the pair `(module path, structural path)`. The structural path MUST be composed of AST-node kinds plus declared names where available and ordinal indices otherwise. The call-id MUST be stable across non-semantic edits (blank lines, whitespace reflow, renaming an unused local) per the bootstrap scenario.

#### Scenario: Two builds produce identical call-ids

- **WHEN** the same `.nous` source tree is built twice
- **THEN** every semantic call site has the identical call-id in both builds

#### Scenario: Call-id survives whitespace reflow

- **WHEN** a `.nous` source is reformatted to change only whitespace and blank lines
- **THEN** every semantic call site keeps its prior call-id

#### Scenario: Call-id survives unused-local rename

- **WHEN** a `.nous` source renames a local that no semantic call site references
- **THEN** every semantic call site keeps its prior call-id

### Requirement: Per-source outputs are `.py`, `.pyi`, and a source-map JSON entry

The v1 compiler SHALL emit, for every accepted `.nous` source, three sibling outputs: a Python `.py` module, a `.pyi` stub consumable by pyright without executing `nous.runtime`, and a source-map JSON entry linking every line of the emitted `.py` back to a line of the originating `.nous` source. The three MUST be produced by a successful build and by `--emit=python-only`.

#### Scenario: Three sibling outputs appear on successful build

- **WHEN** `nous build` compiles `foo.nous`
- **THEN** `foo.py`, `foo.pyi`, and a source-map JSON entry for `foo` all exist on disk

#### Scenario: Source-map entry covers every emitted line

- **WHEN** the v1 compiler emits a `.py` of N lines
- **THEN** the source-map entry has an origin line for every one of the N emitted lines

### Requirement: Each build emits one compiled artifact bundling the call-id map

The v1 compiler SHALL emit, per `nous build` invocation, a single compiled-artifact file that bundles the call-id map for every semantic call site in the build. The artifact MUST be omitted when `--emit=python-only` is passed and MUST be present otherwise. The on-disk shape of the artifact is the contract the runtime capability will consume.

#### Scenario: Artifact bundle is emitted by default

- **WHEN** `nous build` runs without `--emit=python-only`
- **THEN** exactly one compiled-artifact file is written
- **AND** that file carries the call-id map for the whole build

#### Scenario: Artifact bundle is omitted under `--emit=python-only`

- **WHEN** `nous build --emit=python-only` runs
- **THEN** no compiled-artifact file is written
- **AND** the per-source `.py`, `.pyi`, and source-map outputs are still written

### Requirement: The v1 reject-list is five literal AST patterns

The v1 compiler's reject-list SHALL contain exactly the five uncontainable Python patterns the bootstrap `python-compat` spec enumerates, each implemented as a literal AST pattern match. v1 MUST NOT extend the reject-list beyond those five. Each rejection MUST name the offending call site, the rule id, and a one-line remediation hint.

#### Scenario: `exec` call is rejected

- **WHEN** a source contains `exec("print(1)")`
- **THEN** `nous build` exits non-zero
- **AND** the error names the dynamic-code-execution rule id

#### Scenario: `threading.Thread` is rejected

- **WHEN** a source constructs `threading.Thread(target=f)`
- **THEN** `nous build` exits non-zero
- **AND** the error names the multithreading rule id

#### Scenario: `subprocess.run` is rejected in v1

- **WHEN** a source calls `subprocess.run([...])`
- **THEN** `nous build` exits non-zero
- **AND** the error names the subprocess rule id and the deferral of declared-tool wrapping

#### Scenario: An ordinary metaclass construct passes through

- **WHEN** a source defines a metaclass or a descriptor
- **THEN** the v1 compiler accepts it

### Requirement: `--emit=python-only` is supported for human inspection

The v1 compiler SHALL support the `--emit=python-only` flag on `nous build`. Under this flag the compiler MUST still emit the three per-source outputs (`.py`, `.pyi`, source-map JSON) and MUST skip the compiled-artifact bundle. The flag MUST NOT change the content of any per-source output.

#### Scenario: Flag skips the artifact bundle

- **WHEN** `nous build --emit=python-only` runs
- **THEN** no compiled-artifact bundle appears on disk
- **AND** every per-source `.py`, `.pyi`, and source-map output appears unchanged from a flagless build

### Requirement: The v1 cache is per-module, keyed by source content hash

The v1 compiler SHALL maintain a per-module cache keyed by the source content hash of each `.nous` file. On a rebuild, a module whose source hash matches its cache entry MUST reuse the cached `.py`, `.pyi`, source-map entry, and call-id assignments without re-elaboration. A module whose source hash changes MUST be recompiled. v1 MAY rebuild the compiled-artifact bundle from scratch whenever any module changed.

#### Scenario: Unchanged module reuses its cache entry

- **WHEN** a rebuild runs with no change to module `foo.nous`
- **THEN** the v1 compiler does not re-elaborate `foo.nous`
- **AND** the emitted `foo.py`, `foo.pyi`, source-map entry, and call-id assignments match the prior build

#### Scenario: Changed module is recompiled

- **WHEN** a rebuild runs after `foo.nous` is edited
- **THEN** the v1 compiler re-elaborates `foo.nous`
- **AND** the compiled-artifact bundle is rebuilt for the whole build
