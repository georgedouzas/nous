# Spec Delta

## Purpose

Defines the Nous → Python compiler: what surface syntax it accepts, what it elaborates into plain Python, how it assigns stable call-ids, what it emits alongside the Python output, and which Python patterns it rejects at build time.

## ADDED Requirements

### Requirement: The compiler accepts a Python superset

The compiler SHALL accept, for any `.nous` source file, the union of Python 3.11+ grammar and the Nous surface additions (`agent`, `semantic type`, semantic control-flow forms, `parallel for`, exhaustive `match` extensions, and declared Python-import wrappings). A source file containing only Python 3.11+ constructs that pass the reject-list MUST compile without modification.

#### Scenario: Pure Python source compiles unchanged

- **WHEN** `nous build` is given a `.nous` file containing only plain Python
- **AND** no reject-list pattern appears
- **THEN** compilation succeeds
- **AND** the emitted `.py` is equivalent to the input

#### Scenario: Nous additions are parsed natively

- **WHEN** a source uses `agent`, `semantic type`, `parallel for`, or `Answer[T]`
- **THEN** the compiler parses the construct natively without requiring a preprocessor step

### Requirement: Nous additions elaborate to plain Python plus `nous.runtime` calls

The compiler SHALL elaborate every Nous-added construct into plain Python that imports from `nous.runtime` and calls into it. No elaboration output MAY use non-standard Python syntax. The elaboration mapping MUST be documented and stable across compiler minor versions.

#### Scenario: `agent` elaborates to a `@nous.agent` class

- **WHEN** a source declares `agent Foo: def __init__(self): "sys prompt"`
- **THEN** the emitted Python contains `@nous.runtime.agent\nclass Foo: ...`
- **AND** the system-prompt docstring is preserved verbatim

#### Scenario: Semantic `if` elaborates to a recorded branch

- **WHEN** a source writes `if judge("x", msg): A else: B`
- **THEN** the emitted Python wraps the judge call through `nous.runtime.semantic_branch(call_id="...", predicate=..., subject=...)`
- **AND** the call_id is a compile-time constant

### Requirement: The compiler assigns a stable call-id to every semantic call site

The compiler SHALL assign, to every semantic call site (semantic `if`/`while`/`for` branches, `judge`/`satisfies`/`fuzzy_match`/`extract`/`classify`/`revise`/`summarize`/`ask_user` calls, and semantic type checks), a stable `call_id` derived from its enclosing module path, function path, loop iteration key, and lexical position. Two builds of the same source tree MUST produce identical call-ids.

#### Scenario: Call-ids are stable across builds

- **WHEN** the same source tree is built twice on different machines
- **THEN** every semantic call site produces the same `call_id` in both builds

#### Scenario: Call-ids survive non-semantic edits

- **WHEN** a non-semantic edit (adding a blank line, reflowing whitespace, renaming an unused local) is applied
- **THEN** the call-id of each semantic call site is unchanged

### Requirement: The compiler emits a compiled artifact per `nous build`

For every `nous build`, the compiler SHALL emit a single compiled artifact containing the compiled Python modules, the `.pyi` stubs, the call-id map, the source content hash, the toolchain version, the resolved dependency lockfile reference, and the manifest. The artifact's format MUST match the toolchain capability's format requirement.

#### Scenario: Artifact carries required metadata

- **WHEN** `nous build` succeeds
- **THEN** the artifact exposes the format version, toolchain version, source content hash, call-id map, dependency references, and manifest

### Requirement: The compiler applies the determinism reject-list

The compiler SHALL apply the reject-list defined by the `python-compat` capability. A rejected pattern MUST cause the build to exit non-zero and MUST NOT emit an artifact. The compiler MUST report the offending call site, the rule id, and a one-line remediation hint.

#### Scenario: Rejected pattern fails the build

- **WHEN** a source contains a reject-list pattern
- **THEN** `nous build` exits non-zero
- **AND** names the offending call site, the rule id, and a one-line remediation

### Requirement: The compiler emits a source map

The compiler SHALL emit a source map linking every line of generated Python back to a line of the originating `.nous` source. Debuggers (pdb, debugpy) MUST be able to use the map to show Nous source during stepping.

#### Scenario: Source map covers every generated line

- **WHEN** a source compiles successfully
- **THEN** every emitted Python line has a source-map entry naming its `.nous` origin file and line

### Requirement: The compiler validates decorator composition

The compiler SHALL check at build time that decorator policies compose consistently — a `@budget` on a method cannot exceed its enclosing class or module budget; a `@requires(policy=P)` cannot be weakened by a nested call; `@test` and `@fixture` from `nous.std.test` are only applied to module-level functions.

#### Scenario: Budget overflow is rejected

- **WHEN** a method declares `@budget(tokens=100_000)` inside a class whose class-level `@budget` is 50_000
- **THEN** `nous build` exits non-zero
- **AND** names both budget scopes

### Requirement: The compiler exposes `--emit=python-only` for inspection

The compiler SHALL support `nous build --emit=python-only` that writes the generated `.py` + `.pyi` + source map without producing the compiled artifact. The command MUST be used only for human inspection and debugging; the written Python MUST NOT be a supported deployment artifact.

#### Scenario: python-only emission writes sources

- **WHEN** `nous build --emit=python-only` runs
- **THEN** the generated `.py`, `.pyi`, and source-map files appear on disk
- **AND** no `.nxc` artifact is written

### Requirement: Compilation is incremental at the module level

The compiler SHALL recompile only modules whose source content hash changed, plus their downstream dependents. An unchanged module MUST reuse its previously-emitted `.py`, `.pyi`, and call-id assignments.

#### Scenario: Unchanged module is not recompiled

- **WHEN** a build runs after a prior successful build with no source change
- **THEN** no emission step runs for any module whose content hash matches the prior build
- **AND** the call-id map is reused
