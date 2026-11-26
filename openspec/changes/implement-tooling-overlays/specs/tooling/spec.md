# Spec Delta

## Purpose

Specifies the v1 reference implementation of the `tooling` capability — two editor-side artifacts delivered together: a pyright/pylance plugin and a debugpy adapter extension. These additions narrow the bootstrap `tooling` contract's first deliverable milestone without modifying any bootstrap requirement. Surfaces deferred to later changes (trace viewer UI, cost profiler UI, verdict replacement and re-run, inline cost rendering, run-log verdict overlay over active source, debugger permission enforcement) remain governed by the bootstrap contract and are explicitly out of scope here.

Design decisions **D5** (tooling as overlay, not bespoke) and **D8** (TypeScript LSP plugin, Python debugpy extension) from the bootstrap design document are the direct parents of this delta.

## ADDED Requirements

### Requirement: The LSP plugin loads the compiler-emitted `.pyi` set

The v1 LSP plugin SHALL load, for every open workspace, the `.pyi` stub set produced by the `compiler` capability's emission step, and MUST feed it to pyright/pylance so pyright recognizes every Nous-added type without a bespoke LSP server. The plugin MUST NOT introduce Nous types through any other channel.

#### Scenario: Pyright recognizes `Answer[T]` from the compiled stubs

- **WHEN** a workspace contains a compiled `.pyi` set emitted by `nous build`
- **AND** pyright runs with the Nous plugin loaded
- **THEN** every reference to `Answer[T]`, `agent` classes, and `semantic type` declarations resolves to the type declared in the `.pyi`
- **AND** no bespoke LSP server is contacted

#### Scenario: Missing `.pyi` set is surfaced as a plugin diagnostic

- **WHEN** a workspace has no `.pyi` output (the user has not yet run `nous build`)
- **THEN** the plugin emits one diagnostic naming the missing `.pyi` directory and the command to produce it
- **AND** pyright is not fed partial stubs

### Requirement: The LSP plugin returns hover info with declared return type, cost, and permissions

On hover over a semantic call site, the v1 LSP plugin SHALL return the symbol's declared return type, declared cost (tokens, wall-clock, USD), and declared permissions, sourced from the compiler's `.pyi` output and the `nous.std` manifest. The plugin MUST NOT compute cost or permissions itself; its single source of truth is the compiler's output.

#### Scenario: Hover on a `judge` call reports type, cost, and permissions

- **WHEN** the user hovers over a call to `judge(predicate, subject)`
- **THEN** the hover payload includes the declared return type from the `.pyi`
- **AND** the hover payload includes declared cost in tokens, wall-clock, and USD from the stdlib manifest
- **AND** the hover payload includes declared permissions from the symbol's `@requires(...)` decorator as serialized in the `.pyi`

#### Scenario: Hover on a user-declared `@budget`-decorated method reports its budget

- **WHEN** the user hovers over a method decorated `@budget(tokens=10_000, wall_clock="5s", usd=0.10)`
- **THEN** the hover payload reports those declared cost fields verbatim

### Requirement: The LSP plugin streams determinism-linter diagnostics on save

On save of any `.nous` source, the v1 LSP plugin SHALL invoke `nous build`'s determinism linter, project its output into LSP `Diagnostic` objects, and forward them to pyright's diagnostics channel. Each diagnostic MUST carry a source location (file, line, column) and the matched rule id. The plugin MUST NOT implement any determinism rule itself.

#### Scenario: A determinism-linter rule fires in the editor

- **WHEN** a save triggers the plugin's lint invocation
- **AND** `nous build` reports a rule-id `D-7-threads` match at `module.nous:42:4`
- **THEN** pyright receives one `Diagnostic` at `module.nous:42:4` naming the matched rule id `D-7-threads`

#### Scenario: Save-triggered lint is debounced and cancellable

- **WHEN** the user saves twice within 250 ms
- **THEN** the plugin invokes `nous build`'s determinism linter at most once for the two saves
- **AND** cancels any in-flight prior invocation before the second

### Requirement: The debugger extension installs over debugpy and speaks DAP

The v1 debugger extension SHALL install as a debugpy adapter extension and MUST expose all its Nous-specific behavior through the Debug Adapter Protocol. Any DAP-compatible client (VSCode, PyCharm, Neovim DAP) attaching to the extension MUST inherit the full v1 debugger surface with no client-side plugin.

#### Scenario: A DAP client receives Nous debugger operations

- **WHEN** a DAP client connects to a Nous program running under the debugpy extension
- **THEN** the step-over-semantic and load-run-log operations are present on the DAP operation list
- **AND** no client-side Nous plugin is required for either to appear

#### Scenario: VSCode's bundled debugpy is one supported host

- **WHEN** VSCode launches a Nous program using its bundled debugpy
- **AND** the Nous extension entry point is registered
- **THEN** the Nous debugger behavior is available in that VSCode session

### Requirement: Step-over at a semantic call pauses immediately after return

The v1 debugger SHALL expose a step-over operation on every semantic call site. Executing step-over MUST pause the program at the statement immediately following the semantic call's return, before any subsequent statement runs. The debugger MUST use the compiler-emitted source map to resolve the pause location back to the originating `.nous` source line.

#### Scenario: Step-over pauses after the semantic call returns

- **WHEN** the user issues step-over at a `judge(...)` call on line 10 of `m.nous`
- **THEN** execution pauses at the statement on line 11 of `m.nous`
- **AND** the semantic call has returned before the pause

#### Scenario: Step-over falls back to generated Python when the source map lacks an entry

- **WHEN** the source map has no entry for the return site
- **THEN** the pause occurs at the corresponding generated `.py` line
- **AND** the debugger emits a DAP output event naming the missing source-map entry

### Requirement: The debugger exposes verdict, provenance, confidence, and cost on the stopped frame

When the v1 debugger pauses on a semantic call's return site, the stopped frame SHALL expose, through DAP `scopes`, the verdict, provenance, confidence, declared cost, and consumed cost read from the run-log entry the runtime wrote for that call. No additional plugin is required on the DAP client to view the fields.

#### Scenario: Stopped frame carries the semantic result fields

- **WHEN** the debugger pauses after a `fuzzy_match(...)` step-over
- **THEN** the stopped frame's DAP `scopes` contain a `Semantic` scope
- **AND** the `Semantic` scope exposes `verdict`, `provenance`, `confidence`, `cost.declared`, and `cost.consumed` with the values from the run-log entry for that call

#### Scenario: Scope values match the run log for the same `call_id`

- **WHEN** the paused frame reports `call_id = X`
- **AND** the user opens the run log at entry `X`
- **THEN** the frame's `verdict`, `provenance`, `confidence`, declared cost, and consumed cost equal the values in run-log entry `X`

### Requirement: The debugger loads a run log and exposes each entry by call id

The v1 debugger SHALL accept a path to a run log via a DAP command (`nous.loadRunLog`), parse the log, and expose each entry by its `call_id`. For each loaded entry, the debugger MUST produce a DAP `source` reference pointing to the originating `.nous` source location via the compiler-emitted source map, so a DAP client can open that location on click.

#### Scenario: Loading a run log exposes each entry by `call_id`

- **WHEN** the user issues `nous.loadRunLog` with a path to a valid run log
- **THEN** every entry in the log becomes addressable by its `call_id`
- **AND** each entry exposes a DAP `source` pointing to the originating `.nous` file and line

#### Scenario: An entry whose source map is missing is still listed

- **WHEN** a loaded run-log entry's `call_id` is not present in the compiler-emitted source map
- **THEN** the entry remains addressable by `call_id`
- **AND** the entry's `source` reference carries a `missingSourceMap` hint instead of a file path

#### Scenario: Call ids in the loaded log match stopped-frame call ids

- **WHEN** a run log is loaded and a step-over pauses at `call_id = X`
- **THEN** the loaded entry `X` matches the stopped frame's `call_id`
- **AND** the two views of the same call are addressable through the same identifier
