# Proposal

## Why

The bootstrap change ([bootstrap-nous-language](/Volumes/T7/Projects/Personal/nous/openspec/changes/bootstrap-nous-language/)) pinned the observable contract of the `tooling` capability and, in design decisions **D5** and **D8**, declared that Nous's editor experiences are delivered as plugins on top of pyright/pylance and debugpy rather than as a bespoke LSP/debugger. The bootstrap requirement set covers the full long-run tooling surface — trace viewer, cost profiler, verdict replacement, run-log overlay, permission enforcement — in one pass so later work has a stable target.

A v1 implementation that shipped every surface at once would stall on the pieces that depend on runtime capabilities not yet built (branched run logs, the permission layer, the compaction-aware query API behind a trace viewer). The faster, better-sequenced move is to ship the two artifacts that unblock **day-one** Nous editing — type-aware `.pyi` ingestion plus a DAP-speaking debugger that can report semantic verdicts — and defer the surfaces that wait on runtime work. This change proposes that narrowed v1 and records which bootstrap requirements each new artifact satisfies and which remain deferred.

## What Changes

- Narrow the v1 reference implementation of `tooling` to two editor-side artifacts — a pyright/pylance plugin (`nous.pyright_plugin`) and a debugpy adapter extension (`nous.debugpy_extension`) — delivered and installed independently.
- Specify the LSP plugin's static ingestion of the compiler's emitted `.pyi` set so pyright/pylance recognize `Answer[T]`, `agent` classes, and `semantic type` declarations with no bespoke LSP server.
- Specify the LSP plugin's hover payload on semantic call sites — declared return type, declared cost (tokens, wall-clock, USD), declared permissions — sourced from the compiler's `.pyi` output and the stdlib manifest.
- Specify the LSP plugin's streaming of `nous build`'s determinism-linter diagnostics into the editor on save, each diagnostic carrying its source location and the matched rule id.
- Specify the debugger extension's installation over debugpy and conformance to the Debug Adapter Protocol so any DAP client (VSCode, PyCharm, Neovim DAP) inherits the capability.
- Specify debugger step-over at semantic call sites — pause immediately after the call returns, with verdict, provenance, confidence, and declared/consumed cost accessible on the stopped frame.
- Specify the debugger's run-log loader — given a path to a run log, expose each entry by `call_id` and locate the originating `.nous` source via the compiler-emitted source map.
- Record the v1 out-of-scope list: trace viewer UI, cost profiler UI with budget-fraction flags, verdict replacement and re-run-from-branch, inline cost rendering at clean call sites, run-log verdict overlay over active source, and permission enforcement at debugger-initiated primitive invocations.

No bootstrap requirement is modified; this change only narrows the `tooling` capability's first concrete milestone.

## Capabilities

### New Capabilities

<!-- None. This change narrows an already-declared capability. -->

### Modified Capabilities

- `tooling`: Adds the v1 implementation requirements for the two editor-side artifacts (LSP plugin and debugpy extension). Does not modify the bootstrap-defined long-run contract; adds requirements that narrow and sequence the first deliverable milestone of that contract.

## Impact

- **Affected code**: Creates `tools/pyright_plugin/` (TypeScript) and `src/nous/debugpy_extension/` (Python) under the still-to-be-created project source tree. No existing code is touched.
- **APIs**: Fixes the DAP surface for Nous's debugger (operations, arguments, response shapes) and the hover / diagnostic surface of the LSP plugin. Later tooling changes that layer trace-viewer, cost-profiler, verdict-replacement, overlay, and permission-enforcement features onto these artifacts MUST preserve the v1 surface.
- **Dependencies**: Anchors a build-time dependency on pyright (as a plugin host) and debugpy (as the adapter base). Both are declared external dependencies of the Nous tooling tree; the Nous runtime does not depend on them.
- **Systems**: Depends on the compiler emitting `.pyi` stubs and a source map (per the bootstrap `compiler` capability) and on the runtime writing a well-formed run log (per the bootstrap `runtime` capability). The debugger and LSP MUST be able to run against the artifacts those capabilities' first implementations emit.
- **Users**: Nous users get a working pyright plugin and a working DAP debugger on day one. The surfaces deferred to later changes are named explicitly in this proposal's out-of-scope list so expectations are clear.
