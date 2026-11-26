# Design

## Context

This change is the first implementation landing on top of the [bootstrap-nous-language](../bootstrap-nous-language/) proposal. See that change's [design.md](../bootstrap-nous-language/design.md) for the full rationale. The capability-level contract for the runtime is fixed in bootstrap's [specs/runtime/spec.md](../bootstrap-nous-language/specs/runtime/spec.md); this design chooses implementation shapes for the subset we ship in v1.

The design is deliberately narrow. The job of v1 is to prove, on one machine with one vendor adapter and judged-only semantic checks, that bootstrap's **D1** (replay-first execution) can be realized with a small Python package the emitted `.py` modules can import. Everything that is not needed to prove D1 is deferred.

## Goals / Non-Goals

**Goals:**

- Land a `nous.runtime` Python 3.11+ package whose public surface matches the function and class names the compiler will emit calls to.
- Land a single-file append-only run-log format that is small enough to read in one review, forward-compatible with later segmentation work, and reproducible across machines when the compiled artifact and inputs match.
- Make replay correctness the first observable property of the package: a `ReplayDivergence` raised at the first unexpected call, not silent recomputation.
- Make the model-adapter boundary explicit as a protocol so future vendor adapters slot in without disturbing the runtime core.
- Keep the Answer envelope shape identical to what bootstrap's `type-system` capability already defines, so `.pyi` emission in a later compiler change requires no renames.

**Non-Goals:**

- No side-channel recording. `time`, `random`, `uuid`, env/file/network reads are not hooked by this change; a future `implement-python-compat-hooks` change owns those. This narrows bootstrap's "every recorded side-channel call writes a run-log entry" requirement to **semantic** calls only in v1.
- No log compaction, segmentation, or `nous compact` CLI. Bootstrap's segmentation/compaction requirement is deferred to a future runtime change; v1 writes one file per run.
- No validator-mode or hybrid-mode semantic checks. Bootstrap's `type-system` requirement for three modes stands at the capability level; v1's runtime only implements the `judged` path (`semantic_check` always invokes an adapter, never a local validator).
- No attestation, signing, or cross-machine replay.
- No second model adapter. One Anthropic-shaped stub is enough to prove the protocol.
- No `nous.run` entrypoint for plain-Python callers. Tests drive the surface directly.

## Decisions

### R1. `Answer[T]` is a `typing.NamedTuple`, not a pydantic model, in v1

`Answer` lands as `typing.NamedTuple('Answer', value, provenance, confidence)`. This keeps the runtime free of a pydantic dependency and makes the envelope cheap to construct on every semantic return. The bootstrap `type-system` spec requires `Answer[T]` to be *visible to Python tools as pydantic-compatible* via the compiler's `.pyi` emission; that is a compiler obligation, not a runtime obligation. The runtime's job is to produce a shape whose fields pyright can describe — NamedTuple satisfies this.

**Alternatives considered:** A pydantic `BaseModel` (adds a mandatory dependency to a package every emitted `.py` imports; `BaseModel.__init__` is hot-path overhead on every semantic return). A plain dataclass (equivalent to NamedTuple but gives up tuple-destructuring, which reads well in tests).

### R2. Run log is a single JSON-lines file; one entry per semantic call

v1 writes one file per run, under a path derived from the run id, with one JSON object per line. Each line carries exactly the fields bootstrap's runtime spec requires: `call_id`, `kind="semantic"`, `inputs_hash`, `verdict`, `provenance`, `confidence`, `model_id`, `cost`, `t_start`, `ancestry`. Append is the only write mode. This lets a replay reader stream the file and build an index without parsing a bespoke binary layout.

**Alternatives considered:** SQLite (overkill for v1; adds a schema-migration burden). A binary format (premature optimization; forecloses on hand-inspection). Multiple files per run (bootstrap's segmentation work is the right place to introduce multiple files; v1 would be inventing a layout it has to rewrite).

### R3. Replay is strict: first divergence halts the run

When replay is active, the runtime looks up each `call_id` in a pre-loaded index of the prior log. Any of the following raises `ReplayDivergence` immediately: no entry for `call_id`; entry exists but `inputs_hash` differs; the call reaches a `call_id` out of the expected sequence under its ancestry key. There is no "best effort" or "fall through to live call" mode in v1. This makes replay correctness the first observable property of the package.

**Alternatives considered:** "Loose" replay that falls back to the live adapter on miss (hides the drift bootstrap D1 exists to surface). Warning-only divergence (invalidates the audit guarantee).

### R4. `parallel_for` uses a bounded thread pool with iteration-index ordering

v1 implements `parallel_for(call_id, iterable, body)` over a `concurrent.futures.ThreadPoolExecutor` with a bounded worker count. Each dispatched task is tagged with its iteration index; results are reassembled into a list indexed by iteration position regardless of actual completion order. Log entries for calls nested inside the body are emitted under an `ancestry` key that encodes `(parent_call_id, iteration_index)` so replay reconstructs the same per-iteration sequence.

**Alternatives considered:** `multiprocessing` (bootstrap's reject-list bans it; also forecloses on later asyncio integration). `asyncio` (viable long-term, but v1's adapter stub is synchronous; introducing an event loop adds surface we do not need to ship). Unordered reassembly (violates bootstrap's "parallel results reassemble in deterministic order" requirement).

### R5. `ModelAdapter` is a `typing.Protocol`, not an abstract base class

v1 defines `ModelAdapter` as a `typing.Protocol` with a single method, `judge(prompt, inputs, config) -> AdapterResult`, returning the verdict, confidence, provenance, model id, and cost. This keeps the adapter boundary structural: a vendor adapter is anything whose shape matches, no inheritance required. The Anthropic-shaped reference stub lives at `nous.runtime.adapters.anthropic`.

**Alternatives considered:** Abstract base class (nominal inheritance adds boilerplate for no gain in Python). Function-type adapter (loses the natural place to hang configuration and auth).

### R6. The judged-mode narrowing is explicit in v1's `semantic_check`

Bootstrap's `type-system` spec lets a semantic type declare one of three check modes. v1's `semantic_check(call_id, type, *args)` implements **only** the judged path: it always calls `ModelAdapter.judge` and always writes a `kind=semantic` log entry. A caller declaring validator or hybrid mode gets a `NotImplementedError` with a reference to the deferred change. This keeps v1's surface honest about what it actually does.

**Alternatives considered:** Silent fall-through to a "try validator, then model" shim (adopts the hybrid mode's shape without its semantics). Stubbing all three modes with the same body (makes future implementation changes harder to review because the surface already looks done).

### R7. Semantic exceptions share a common `NousError` base

The six exception classes (`Refusal`, `LowConfidence`, `Hallucinated`, `ToolTimeout`, `BudgetExceeded`, `ReplayDivergence`) derive from a single `NousError(Exception)` base. Each carries `call_id`, `call_site`, and a `reason` string as structured fields. User code can catch `NousError` to handle any semantic exception uniformly, or catch each subtype by name as bootstrap requires.

**Alternatives considered:** No common base (user code that wants a generic semantic-exception handler has to list all six). Separate hierarchies per kind (overgeneralizes; bootstrap already treats the six as peers).

### R8. `load_call_ids(module_file)` reads a sidecar JSON next to the emitted `.py`

The compiler (future change) emits a `<module>.callids.json` sidecar carrying the compile-time call-id map per module. v1's `load_call_ids` reads that sidecar for a given module file path and returns the mapping. The runtime uses the file verbatim; it does not synthesize ids, matching bootstrap's "call-ids are assigned at build time, not at execution time" requirement.

**Alternatives considered:** Embed call-ids as module-level constants inside the emitted `.py` (makes human-inspection of the emitted Python noisier; makes the compiler's call-id emission coupling tighter than it needs to be).

### R9. `@budget` and `@requires` are recorded-not-ignored no-ops for enforcement in v1

Bootstrap's runtime spec requires budgets to compose and to raise `BudgetExceeded` on exhaustion. v1 lands the decorators and records their declared values on the enclosing call's context, but only enforces token and model-cost budgets observed through the adapter result. Wall-clock, iteration, and the full composition tree are deferred to a later `implement-runtime-budgets` change. The surface is final; the enforcement scope narrows for v1.

**Alternatives considered:** Full enforcement in v1 (pulls in a scheduler and a budget-tree data structure that is not needed to prove D1). Omit the decorators (forces the compiler change to introduce them before anything runs, inverting the dependency order).

## Risks / Trade-offs

- **Risk:** v1's single-file run-log format will be the de facto format every reviewer compares later segmented formats against. → Mitigation: R2 pins the exact per-line fields; segmentation can reorganize files without touching the per-entry shape.
- **Risk:** The judged-only narrowing in R6 is easy to miss; a user may declare a validator-mode type and be surprised by `NotImplementedError`. → Mitigation: the error message names the deferred change and the mode requested; v1's spec requirement is explicit.
- **Risk:** The Protocol-based adapter boundary (R5) loses the discoverability an ABC gives. → Mitigation: the reference stub is the canonical example; later vendor-adapter changes will add a conformance test suite.
- **Trade-off:** NamedTuple for `Answer[T]` (R1) means `.value` destructuring via index 0 works even when the compiler's unwrap-check has not fired yet. The language-core unwrap-check enforcement lives at build time; the runtime's job is to produce the shape.
- **Trade-off:** Deferring side-channel hooks (per out-of-scope) means a program that calls `time.time()` inside a semantic call's inputs sees drift under replay. This is acceptable for v1 — tests either avoid clocks in inputs or pre-normalize them — and is exactly what motivates the next `python-compat-hooks` change.

## Open Questions

- Whether the sidecar JSON path (R8) is `<module>.callids.json` or embedded in a build-tree manifest. v1 ships the per-module sidecar; a later toolchain change may consolidate.
- What the exact confidence scale is (`[0.0, 1.0]` vs. a bounded integer). v1 uses `float` in `[0.0, 1.0]`; later stdlib work may refine.
- How the Anthropic-shaped adapter stub authenticates in tests. v1 ships it as a stub that accepts a `fake_response` kwarg; real auth is deferred to a vendor-adapter change.
