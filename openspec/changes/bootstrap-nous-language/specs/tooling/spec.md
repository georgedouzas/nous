# Spec Delta

## Purpose

Defines the observable contracts Nous's debugger, trace viewer, cost profiler, replay harness, and editor experience must honor — delivered as **overlays on top of inherited Python tooling** (pyright/pylance, debugpy, ruff) rather than bespoke reimplementations.

## ADDED Requirements

### Requirement: The debugger is built on top of debugpy

The Nous debugging experience SHALL be delivered as a **debugpy adapter extension**, not a bespoke debugger. The extension MUST make every Nous debugger capability (step-over, replace-verdict, re-run) available through the Debug Adapter Protocol so any DAP-compatible client (VSCode, PyCharm, Neovim DAP) inherits it.

#### Scenario: Any DAP client sees the Nous debugger

- **WHEN** a DAP client connects to the Nous debugpy extension
- **THEN** the step-over, replace-verdict, and re-run capabilities are exposed as DAP operations

### Requirement: The debugger can step over a semantic call

The debugger SHALL expose a step-over operation on every semantic call (semantic `if`, `judge`, `fuzzy_match`, semantic type check, `extract`, `classify`, `satisfies`, `ask_user`). Stepping over a semantic call MUST pause execution immediately after the call, with the verdict, provenance, confidence, and cost accessible to the user.

#### Scenario: Step over pauses after the verdict

- **WHEN** the user steps over a semantic call
- **THEN** execution pauses immediately after the call
- **AND** the verdict, provenance, confidence, and cost are available for inspection

#### Scenario: Step over records as a replay-faithful execution

- **WHEN** the debugger steps over a semantic call during a fresh run
- **THEN** the call's verdict is written to the run log identically to a non-debugged run

### Requirement: The debugger can replace a semantic verdict and re-run from that point

The debugger SHALL allow the user to replace a recorded verdict at a chosen call id and re-run the program from that call. The re-run MUST use the altered verdict and MUST produce a new run log branched from the alteration point.

#### Scenario: Verdict replacement branches the run log

- **WHEN** the user replaces the verdict at call id `C`
- **AND** re-runs from `C`
- **THEN** execution uses the replacement verdict at `C`
- **AND** the new run log is marked as branched from the original at `C`

### Requirement: The trace viewer renders the run log with required filters

A conforming trace viewer SHALL render the run log and MUST support filtering by call site, semantic type, verdict, confidence range, cost range, and model id. Each log entry MUST be clickable to reveal its inputs hash, verdict, provenance, confidence, consumed cost, seed, and temperature.

#### Scenario: Filter narrows displayed entries

- **WHEN** the user filters the trace by `type = Sentiment<Negative>` and `confidence < 0.7`
- **THEN** only matching entries are displayed

#### Scenario: Entry detail exposes all recorded fields

- **WHEN** the user opens an entry
- **THEN** inputs hash, verdict, provenance, confidence, consumed cost, seed, temperature, and model id are all displayed

### Requirement: The cost profiler attributes consumed cost per call site and per run

The cost profiler SHALL attribute consumed cost (tokens, model-cost, wall-clock) to every call site and to the enclosing function and run. It MUST compare consumed cost against each scope's declared budget and MUST flag any scope that consumed more than 80 percent of its declared budget as near-limit.

#### Scenario: Profiler attributes cost per call site

- **WHEN** the profiler renders a completed run
- **THEN** each call site shows its consumed tokens, model-cost, and wall-clock
- **AND** the sum of a function's call sites equals the function's reported consumption

#### Scenario: Near-limit scopes are flagged

- **WHEN** a scope consumed more than 80 percent of its declared budget
- **THEN** the profiler flags that scope as near-limit

### Requirement: The replay harness verifies a program against its run log

The replay harness SHALL accept a program and a run log and MUST report, for every semantic call in the log, one of `replayed` (verdict returned from log), `diverged` (inputs changed, `ReplayDivergence` raised), or `missing` (call site no longer exists in the program). The harness MUST exit non-zero if any entry reports `diverged` or `missing`.

#### Scenario: All entries replay cleanly

- **WHEN** the harness runs a program against a matching run log
- **THEN** every entry reports `replayed`
- **AND** the harness exits zero

#### Scenario: Divergence or missing causes non-zero exit

- **WHEN** at least one entry reports `diverged` or `missing`
- **THEN** the harness exits non-zero
- **AND** names every non-`replayed` entry in the report

### Requirement: Tool outputs reference the run log by stable call ids

Every debugger pause, trace entry, profiler row, and replay report SHALL reference call sites by their stable `call_id` as defined by the runtime capability. A user MUST be able to copy a `call_id` from one tool and paste it into another to locate the same call site.

#### Scenario: Call ids are consistent across tools

- **WHEN** the user copies a `call_id` from the trace viewer
- **AND** pastes it into the profiler filter
- **THEN** the profiler locates the same call site

### Requirement: The language server is a pyright/pylance plugin

Nous's language-server experience SHALL be delivered as a **pyright/pylance plugin** fed by the compiler's emitted `.pyi` stubs, not a bespoke LSP. The plugin MUST add Nous-specific capabilities (hover-with-cost, inline cost rendering, run-log verdict overlay) on top of pyright's existing hover, go-to-definition, and workspace-symbol features, without reimplementing them.

#### Scenario: Pyright consumes the compiler-emitted `.pyi`

- **WHEN** pyright is run against a project with a compiled `.pyi` set
- **THEN** every Nous-added type is recognized without a bespoke LSP

### Requirement: The LSP plugin exposes hover, diagnostics, and inline cost

The LSP plugin SHALL implement, for `.nous` sources: hover (showing type, declared cost, and declared permissions of the symbol under the cursor), diagnostics streamed from `nous build`'s determinism linter, and inline rendering of the declared cost of each semantic call site at build-clean time.

#### Scenario: Hover reports type, cost, and permissions

- **WHEN** the user hovers over a semantic call or imported symbol
- **THEN** the LSP returns the symbol's type, declared cost, and declared permissions

#### Scenario: Linter diagnostics stream into the editor

- **WHEN** a save triggers the LSP's lint pass
- **THEN** every diagnostic produced by the determinism linter is reported with source location and rule id

#### Scenario: Inline cost renders at clean call sites

- **WHEN** a semantic call site compiles cleanly
- **THEN** the LSP renders its declared cost inline next to the call

### Requirement: The LSP renders run-log verdicts over the active source

The LSP SHALL render, for the active source file, the verdict and confidence of every semantic call recorded in a selected run log. Selecting a run log in the editor MUST update the rendered verdicts without rebuilding the artifact. The call ids used MUST be the stable ids defined by the runtime capability.

#### Scenario: Selecting a run log overlays verdicts

- **WHEN** the user selects a run log in the editor
- **THEN** every call site in the active file whose call id appears in the log shows its recorded verdict and confidence

### Requirement: Tooling honors the runtime's permissions and cannot invoke a primitive without them

The debugger and replay harness SHALL respect the stdlib's declared permissions. A tool-initiated invocation of a primitive (for example, debugger re-run from a branched verdict) MUST fail with the same permission check as a program-initiated invocation. No tool may bypass declared permissions.

#### Scenario: Missing permission blocks re-run

- **WHEN** the user triggers a debugger re-run through a primitive whose required permission is not granted
- **THEN** the re-run is refused
- **AND** names the missing permission
