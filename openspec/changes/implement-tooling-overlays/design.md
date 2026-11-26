# Design

## Context

See [proposal.md](proposal.md) for motivation. This change produces the v1 reference implementation of the `tooling` capability declared in [bootstrap-nous-language](/Volumes/T7/Projects/Personal/nous/openspec/changes/bootstrap-nous-language/). The bootstrap's design decision **D5** ("tooling is observable behavior over inherited Python tools, not a bespoke tool") and decision **D8** (reference implementation languages — TypeScript for the LSP plugin, Python for the debugpy extension) are already settled; this design builds on them without reopening them.

Constraints on the approach:

- Every v1 surface must preserve the bootstrap `tooling` contract. Narrowing scope means declining to ship a surface yet, never contradicting a bootstrap requirement.
- The two artifacts (LSP plugin and debugger extension) must ship, version, and install independently. A user who wants only type-checking should not have to install the debugger, and vice versa.
- Both artifacts must consume only artifacts the first `compiler` and first `runtime` implementations will emit — the `.pyi` set, the source map, and the run log. No feature in v1 may depend on compiler/runtime work that has not yet been scoped.
- Any Nous-specific feature that could be reasonably provided by pyright or debugpy on their own (go-to-definition, breakpoint management, call-stack rendering) MUST be left to those hosts. The plugins add Nous semantics only.

## Goals / Non-Goals

**Goals:**

- Ship a pyright/pylance plugin that makes a Nous project type-check end-to-end using only the compiler's `.pyi` output.
- Ship a debugpy adapter extension that any DAP client can attach to and that reports semantic verdicts, provenance, confidence, and cost on the stopped frame after a semantic call.
- Preserve D5: no bespoke LSP server, no bespoke debugger — every Nous capability rides on an inherited host.
- Preserve D8: TypeScript for the LSP plugin, Python for the debugger extension, both distributed as plain plugins to their respective hosts.
- Sequence the long-run `tooling` surface so each later change lands on a stable predecessor.

**Non-Goals:**

- No trace viewer UI. The bootstrap tooling requirement on filterable trace rendering is deferred to a later change that depends on a compaction-aware run-log query API.
- No cost profiler UI with budget-fraction flags. Deferred to a later change that depends on the runtime's finalized budget-scope accounting.
- No verdict replacement and no re-run-from-branch flow. Deferred to a later change that depends on runtime support for branched run logs.
- No inline cost rendering at clean call sites. Deferred to a later change bundled with the cost profiler.
- No run-log verdict overlay over active source. Deferred to a later change that depends on the trace viewer's query API.
- No permission enforcement at debugger-initiated primitive invocations. Deferred to a later change that depends on the runtime's permission layer.

## Decisions

### D-T1. v1 scope splits along "static" (LSP) and "dynamic" (debugger)

The two v1 artifacts correspond to the two kinds of information a Nous user needs at the editor: **static** facts the compiler already knows (type, declared cost, declared permissions, determinism-linter diagnostics) and **dynamic** facts a running program produces (verdict, provenance, confidence, consumed cost). Splitting along this seam lets each artifact ship, version, and install independently and lets each depend on only one of the compiler / runtime capability pairs.

This decision narrows bootstrap **D5**, which required that `tooling` be delivered as overlays on pyright/pylance/debugpy/ruff. v1 delivers the pyright and debugpy halves; the ruff half (determinism linter as a ruff rule set) is subsumed by the LSP streaming `nous build`'s diagnostics directly, and is deferred as a standalone ruff plugin.

**Alternatives considered:** A single combined "Nous for VSCode" extension that bundles both (couples release cadence, prevents non-VSCode editors from using the debugger, violates D5's "any DAP client" test). Ship the debugger first and the LSP later (bad sequencing — type-checking failures are seen on every save, debugging is intermittent).

### D-T2. The LSP plugin is a pyright/pylance plugin in TypeScript consuming the compiler's `.pyi` set

Per bootstrap D8, the reference LSP overlay is a TypeScript plugin for pyright/pylance. The plugin treats pyright as the language server and only adds Nous-specific hover, diagnostic streaming, and (in later changes) overlay rendering. Every Nous-added type — `Answer[T]`, `agent` classes, `semantic type` declarations — reaches pyright exclusively through the compiler-emitted `.pyi` set declared by the bootstrap `compiler` capability. No Nous type is introduced via a pyright plugin API; this preserves the "pure compilation target" framing of D3.

**Alternatives considered:** A bespoke LSP server for `.nous` files (violates D5, duplicates pyright's workspace model, forks the Python ecosystem's go-to-definition behavior). Patch pyright directly (unmaintainable; makes Nous a hostage to pyright release cadence).

### D-T3. The debugger is a Python debugpy adapter extension speaking DAP

Per bootstrap D8, the reference debugger is a Python extension over debugpy. The extension installs as a `debugpy.extensions` entry point and exposes its Nous-specific behavior as DAP operations and DAP response fields. Any DAP client — VSCode's built-in, PyCharm's DAP bridge, Neovim DAP — inherits the capability without a plugin per editor.

**Alternatives considered:** A bespoke debugger frontend bundled with a VSCode extension (violates D5, excludes non-VSCode users, duplicates breakpoint/callstack UI). A pdb subclass (fine for CLI, but DAP is the editor-side contract users actually need).

### D-T4. The LSP hover payload sources cost and permissions from the compiler's `.pyi` and the stdlib manifest

The LSP plugin does NOT compute cost or permissions itself. Cost is sourced from the `.pyi` annotations the compiler emits on every stdlib primitive and every `@budget`/`@requires`-decorated symbol. Permissions are sourced the same way. The plugin's job is to render those annotations; the source of truth is the compiler. This keeps the plugin trivially correct for any future stdlib extension.

**Alternatives considered:** Have the plugin call `nous build --hover` (adds latency to every hover, duplicates the `.pyi` contract). Hard-code cost tables in the plugin (brittle — divergence from the stdlib manifest becomes a silent bug).

### D-T5. Determinism-linter diagnostics stream via `nous build --diagnostics --json` on save

The plugin shells out to `nous build --diagnostics --json` on save, projects the JSON into LSP `Diagnostic` objects, and passes them to pyright's diagnostics channel. The compiler is already the owner of the determinism reject-list and determinism-linter rule set (per bootstrap `compiler` capability); surfacing its output is the plugin's only responsibility.

**Alternatives considered:** Reimplement the determinism linter in TypeScript (two sources of truth, guaranteed drift). Run `nous build` in watch mode as a sidecar (works but adds a process the user has to manage; v1 chooses the simpler on-save spawn).

### D-T6. Step-over at a semantic call pauses immediately after return, before the next statement

The debugger's step-over primitive pauses execution at the statement *after* the semantic call returns. The stopped frame carries the run-log entry that the runtime wrote for that call — verdict, provenance, confidence, declared cost, consumed cost — as top-level DAP `scopes` so any DAP client renders them in its variables pane without a plugin. The stopped line is resolved via the compiler-emitted source map; the step-over operation itself is implemented by a debugpy breakpoint placed on the return-site line and removed after one hit.

**Alternatives considered:** Pause before the call so the user can inspect inputs (loses the verdict — the main reason to step over a semantic call in the first place). Pause mid-call via an in-process callback (fragile against async and the parallel scheduler; violates the single-stepping model DAP clients expect).

### D-T7. The run-log viewer is DAP-only in v1 — no standalone UI

Loading a run log is a DAP command (`nous.loadRunLog`) that takes a path, parses the log, and exposes each entry by `call_id` as a DAP `source` object pointing back into the `.nous` source via the compiler's source map. DAP clients already know how to render sources and let the user click to open them; v1 reuses that machinery. The standalone trace-viewer UI is deferred.

**Alternatives considered:** Ship the trace viewer alongside v1 (couples v1 to the compaction-aware run-log query API, which is not yet scoped). Expose the log only through the CLI (`nous log show`) with no editor integration (loses the click-to-source path that is the main user-visible value).

### D-T8. Verdict replacement, permission enforcement, overlay rendering, cost profiler, and trace viewer are deferred

Four bootstrap `tooling` requirements are **not** satisfied in v1 and are deferred to named successor changes:

- **Verdict replacement + re-run from branch** — deferred because the runtime does not yet support branched run logs. Follow-up change depends on a runtime-level "branched segment" primitive.
- **Permission check at debugger-initiated primitives** — deferred because the runtime permission layer is not yet implemented. Follow-up change depends on that layer.
- **LSP run-log verdict overlay over active source** — deferred because overlay rendering wants a compaction-aware query API that the trace viewer will also use. Follow-up change bundles both.
- **Cost profiler with budget-fraction flags** — deferred because the per-scope budget accounting is still finalizing. Follow-up change depends on the runtime's budget-scope API.
- **Trace viewer filterable UI** — deferred, bundled with the overlay work.

Each deferral is a *scope* choice, not a *contract* change: the bootstrap requirements for those surfaces stand; this change just doesn't fulfill them yet.

**Alternatives considered:** Ship stub versions of each deferred surface (worse than not shipping — users would trust them and later deltas would break those trusts). Reopen the bootstrap contract to remove the deferred requirements (violates the "bootstrap is the long-run target" invariant).

## Risks / Trade-offs

- **Risk:** pyright's internal plugin API changes between minor versions. → Mitigation: pin a supported pyright floor in the plugin's `package.json`, test the plugin against that floor and the latest pyright in CI, surface version mismatches as a diagnostic the user sees in the editor.
- **Risk:** debugpy's extension points are not a stable contract. → Mitigation: pin a supported debugpy version in `pyproject.toml`, keep the extension's debugpy-facing surface area small (one extension entry point, no monkey-patching), test against VSCode's bundled debugpy and the latest release in CI.
- **Risk:** `nous build --diagnostics --json` on save adds latency on large projects. → Mitigation: the compiler's own incremental-build requirement caps the cost; the plugin debounces saves at 250 ms and cancels in-flight invocations.
- **Risk:** the source map the debugger consumes is produced by the first compiler implementation, which may ship with gaps. → Mitigation: the debugger's step-over falls back to the generated `.py` line when the source map lacks an entry, with a DAP output-event warning that identifies the gap; CI gates the compiler on source-map completeness.
- **Trade-off:** shipping only the static+dynamic split means the first user who wants verdict replacement has to wait for a later change. Acceptable — the bootstrap contract is stable, and the deferred surfaces have real runtime dependencies that a rushed v1 would paper over.

## Open Questions

- Should the pyright plugin be published as a VSCode marketplace entry or only as an npm package? v1 publishes both; the marketplace entry is a thin wrapper.
- Should the debugpy extension ship bundled with `nous.runtime` or as a separate wheel? v1 ships it as a separate wheel so users can install the runtime without the debugger; a later change may reunite them.
- Which pyright and debugpy version floors to pin. Fixable in tasks.md without reopening the spec.
