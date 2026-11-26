# Proposal

## Why

Agent systems today are written in general-purpose host languages (Python/TypeScript) whose primitives — `if`, `while`, `try`, assignment, functions, classes — have no first-class notion of model calls, confidence, provenance, policy, or replay. Teams rebuild the same ad hoc patterns in every project (pydantic contracts, LangGraph state machines, bespoke retry/validate wrappers, trace loggers, cost budgets), and the resulting programs are neither reproducible nor auditable without extensive scaffolding. The thesis this change captures — that there is room for a narrow, deterministic language whose primitives are "agent-adjusted" — needs a concrete specification before any implementation can begin.

This change bootstraps **Nous**, a deterministic agent language delivered as a **superset of Python**. All (nearly all) valid Python is valid Nous; Nous adds new syntax only where agent semantics genuinely earn it — agents, semantic types, semantic control flow, parallel dispatch, exhaustive match, and the `Answer[T]` envelope. The Nous compiler elaborates these constructs into plain Python plus runtime hooks, so the entire Python ecosystem (pyright/pylance, ruff, black, pytest, pdb, pip/poetry/uv, Jupyter, VSCode) is inherited by compilation target. The analog is TypeScript → JavaScript, not a new standalone language.

Scope here is the design contract and the planning artifacts that anchor later implementation work — not the compiler, runtime, or reference library.

## What Changes

- Define Nous as a **Python superset**: every valid Python construct is valid Nous unless it belongs to a small, named "uncontainable" reject-list (dynamic `exec`/`eval`, multithreading, monkey-patching the recording hooks, `ctypes` without declared wrapping, raw `subprocess` without a declared tool).
- Define the **Nous additions over Python**: `agent` class with parser-enforced structure, `semantic type Name mode=X` declarations, semantic control flow (semantic `if` / `while` / `for`), `parallel for`, exhaustive `match` on tagged types, and the `Answer[T]` provenance+confidence envelope with compiler-enforced unwrap-check.
- Define a type system that mixes Python's structural types (via pydantic/dataclass, unchanged) with native semantic types (`Email`, `Sentiment<Negative>`, `SafeSQL`) and the `Answer[T]` envelope.
- Define the **Nous compiler**: Nous surface syntax, elaboration to Python + runtime hooks, stable call-id assignment, `.pyi` stub emission for Python type-checkers, and the uncontainable reject-list.
- Define a deterministic runtime that **records** every nondeterministic observation — semantic calls (`judge`, `fuzzy_match`, …) **and** Python side-channels (`time`, `random`, `uuid`, file/network reads) — and replays them from a run log. Semantic exceptions (`Refusal`, `LowConfidence`, `Hallucinated`, `ToolTimeout`, `BudgetExceeded`, `ReplayDivergence`) are first-class.
- Define the Nous standard library's built-in primitives — `judge`, `satisfies`, `fuzzy_match`, `ask_user`, `extract`, `classify`, `revise`, `summarize` — as library calls under `nous.std` that the compiler recognizes to attach call-ids and recording hooks.
- Define the required tooling surface: the Nous trace/cost/replay overlays on top of inherited Python tooling (pyright, pylance, debugpy, ruff).
- Define the **deterministic toolchain**: `nous build` (the compiler), `nous run`, `nous replay`, `nous diff`, `nous compact`, `nous attest`, plus the determinism linter, the compiled-artifact format carrying the stable call-id map, and the run-log store format.
- Define the Python compatibility story: Python is both the host language and the compile target. The one declared seam is `from python import foo with wrapping(...)`, used for Python modules the Nous program must treat as opaque external side-channels.
- Establish the initial reference implementation strategy (compiler → Python + runtime library) as a decision anchored in the design document.

This is a greenfield proposal; no behavior is being removed. Nothing shipped yet is broken by this change.

## Capabilities

### New Capabilities

- `compiler`: The Nous → Python compiler. Accepts Nous surface syntax (Python superset plus `agent`, `semantic type`, semantic control flow, `parallel for`, exhaustive `match`, `Answer[T]` unwrap-check). Elaborates to plain Python + runtime hooks. Emits the compiled artifact with the stable call-id map and `.pyi` stubs for Python type-checkers. Owns the uncontainable reject-list.
- `language-core`: The Nous *additions* over Python — `agent`, `semantic type`, semantic `if`/`while`/`for`, `parallel for`, exhaustive `match`, `Answer[T]` unwrap-check, decorator surface (`@budget`, `@requires`, `@test`, `@fixture`). Plain Python constructs inside a `.nous` file pass through unchanged.
- `type-system`: Nous's dual type system — Python's structural types (via pydantic/dataclass, unchanged) plus native semantic types (`validator` / `judged` / `hybrid` modes, tagged parameters), plus the `Answer[T]` envelope with compiler-enforced unwrap-check.
- `runtime`: The deterministic record-and-replay runtime. Every nondeterministic observation — semantic calls and Python side-channels — writes a run-log entry. Replay short-circuits recorded entries without re-invoking the source. Semantic exceptions are first-class.
- `stdlib`: The `nous.std` namespace containing `judge`, `satisfies`, `fuzzy_match`, `ask_user`, `extract`, `classify`, `revise`, `summarize`. These are ordinary library imports whose call sites the compiler recognizes to attach call-ids and recording hooks.
- `tooling`: The debugger, trace viewer, cost/budget profiler, and replay harness, delivered as **overlays** on top of inherited Python tooling (pyright/pylance, debugpy, ruff) rather than bespoke reimplementations.
- `toolchain`: The chain of command-line programs (`build`, `run`, `replay`, `diff`, `compact`, `attest`) plus the determinism linter, compiled-artifact format, and run-log store format. `nous build` *is* the compiler.
- `python-compat`: The Python-compatibility contract — Python as both host and compile target, the `with wrapping(...)` declared seam for opaque Python modules, side-channel recording hooks for Python stdlib, and the compiled `.py` + `.pyi` output format consumable by Python tooling.

### Modified Capabilities

<!-- None. Greenfield proposal. -->

## Impact

- **Affected code**: None at this stage — this is a planning change. Later implementation changes will touch a yet-to-be-created `src/` compiler tree, a `nous` Python runtime package, and a `.nous` test corpus.
- **APIs**: Defines the first external contract for Nous — the compiler surface, the runtime's record/replay/determinism guarantees, the stdlib's call signatures, the compiled-artifact and run-log formats, and the attestation format. Downstream work must treat these as stable interfaces.
- **Dependencies**: Anchors a dependency on Python (3.11+) as both host and compile target. Specific model vendor/SDK choices are deferred to implementation changes.
- **Systems**: Introduces an OpenSpec-tracked spec surface (`compiler`, `language-core`, `type-system`, `runtime`, `stdlib`, `tooling`, `toolchain`, `python-compat`) that future changes will deltify. Establishes the naming conventions and capability boundaries all later work will inherit.
- **Users**: No runnable artifact ships with this change. Readers of the proposal get a single coherent description of Nous they can accept, reject, or redirect before any code is written.
