# Proposal

## Why

The [bootstrap-nous-language](../bootstrap-nous-language/proposal.md) change fixed the capability boundaries of Nous but produced no runnable artifact. Before the compiler, toolchain, tooling, or `python-compat` capabilities can be validated end-to-end, the `runtime` capability needs a reference implementation the other capabilities can import, test against, and emit code into. Without it, every other implementation change is a paper exercise.

This change proposes **`implement-runtime-core`**: the first runnable `nous.runtime` Python package. It is narrow by design — just enough to let a compiled `.py` file (emitted by a future `compiler` change, or hand-written for tests) dispatch a semantic call through a log, replay that call from the log on the next run, raise `ReplayDivergence` when the recorded inputs no longer match, and surface the semantic exceptions as first-class Python types.

The scope is anchored by bootstrap design decisions **D1** (determinism is a replay-first execution model, not deterministic model calls) and **D8** (the reference runtime is a Python package under CPython, imported by the emitted `.py` modules). It deliberately defers everything that is not needed to prove D1 on a single machine, with a single vendor adapter, in judged mode only.

## What Changes

- Add a Python 3.11+ package `nous.runtime` that provides the surface the compiled Python modules import: `Answer`, `call`, `semantic_check`, `parallel_for`, `exhaustive_match`, `require_unwrap`, `load_call_ids`, `@budget`, `@requires`.
- Add an append-only, single-file run-log format whose entries carry `call_id`, `kind=semantic`, `inputs_hash`, `verdict`, `provenance`, `confidence`, `model_id`, `cost`, `t_start`, and `ancestry`, and a reader/writer pair over that format.
- Add a replay mode that short-circuits every recorded semantic call to its logged value and raises `ReplayDivergence` on `inputs_hash` mismatch or missing entry.
- Add the six semantic exception types — `Refusal`, `LowConfidence`, `Hallucinated`, `ToolTimeout`, `BudgetExceeded`, `ReplayDivergence` — as concrete Python classes derived from a common `NousError` base.
- Add a `ModelAdapter` protocol under `nous.runtime.adapters`, plus one reference adapter stub shaped after the Anthropic Messages API that answers judged semantic checks.
- Add a deterministic worker pool for `parallel_for` that reassembles results in iteration-index order regardless of actual completion order.

This change **narrows** bootstrap's `runtime` capability requirements to the subset that v1 ships, and **adds** requirements that are specific to the reference implementation shape (package name, surface symbols, log file format, adapter protocol, exception class hierarchy). It does not modify any bootstrap requirement.

## Capabilities

### Modified Capabilities

- `runtime`: v1 reference implementation lands under `nous.runtime`. The capability already requires every semantic call to log, replay to short-circuit, call-ids to come from the compiler, parallel dispatch to reassemble deterministically, and the six semantic exceptions to be first-class. This change adds narrower requirements that pin the Python package surface, the single-file log format, the model-adapter protocol, the Answer envelope shape, and the judged-only check mode for v1.

### Out of Scope (deferred to later changes)

- Side-channel recording hooks for `time`, `random`, `uuid`, env/file/network reads — belongs to a future `implement-python-compat-hooks` change.
- Log segmentation, compaction, and `nous compact` — bootstrap's runtime requirement for segmentation/compaction stands but is realized in a future `implement-runtime-compaction` change.
- Attestation and signing of run logs.
- Cross-machine or distributed replay.
- Additional model-vendor adapters beyond the Anthropic-shaped stub.
- Validator-mode and hybrid-mode semantic checks (judged only in v1).
- A `nous.run` entrypoint callable from plain Python callers — deferred to a future `python-compat` change.

## Impact

- **Affected code**: Creates a new `src/nous/runtime/` Python package tree. Does not touch the compiler, toolchain, tooling, stdlib, or python-compat capabilities.
- **APIs**: Fixes the externally visible surface of `nous.runtime` for v1 — every function and class name listed above becomes an interface downstream work depends on.
- **Dependencies**: Depends on Python 3.11+ (per bootstrap's open question answer); one HTTP client for the reference adapter stub; no vendor SDK is required to run tests against a fake adapter.
- **Systems**: Produces the first conforming `runtime` implementation that bootstrap's `compiler` and `toolchain` capabilities can target. Subsequent changes (compiler, python-compat, stdlib) will consume the surface pinned here.
- **Users**: No end-user-facing CLI ships with this change. Authors of hand-written `.py` modules that import `nous.runtime` can execute a semantic call, produce a run log, and replay from it.
