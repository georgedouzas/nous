# Design

## Context

See [proposal.md](proposal.md) for motivation. This change produces no runnable artifact; it fixes the design contract that later implementation changes will deltify. The founding thesis — that a new language only wins where formal guarantees matter more than the training-data moat of Python/TS — scopes Nous to regulated workflows, multi-agent orchestration, and long-running state rather than general app code. The design here must honor that scoping and, crucially, the realization reached during exploration: Nous is a **superset of Python** delivered as a compiler + runtime + toolchain (the TypeScript→JavaScript pattern), not a standalone language.

Constraints on the approach:

- The language must be describable without presupposing which model vendor is used or which trace store persists runs. Those are implementation choices for later changes.
- Semantic operations (`judge`, `fuzzy_match`, a semantic `if`) are nondeterministic at the model layer but must be deterministic at the program layer under replay. This is the central design tension.
- The surface must be small enough to specify end-to-end in this proposal and large enough to show that the "agent-adjusted primitive" thesis actually composes.
- Python's ecosystem (pyright/pylance, ruff, black, pytest, pdb, pip/poetry/uv, Jupyter, VSCode) MUST be inherited by Nous programs rather than replaced. Adoption cost is a first-class constraint.

## Goals / Non-Goals

**Goals:**

- Fix the capability boundaries — `compiler`, `language-core`, `type-system`, `runtime`, `stdlib`, `tooling`, `toolchain`, `python-compat` — so later changes have stable seams to deltify against.
- Specify, per capability, the externally observable behavior a conforming implementation must provide, independent of any particular compiler or runtime architecture.
- Record the structural decisions that cannot be deferred without forcing a rewrite later: the Python-superset model, the record-not-ban determinism model, the semantic-type checking model, and the toolchain's role in producing determinism.
- Keep the design small enough that a single reviewer can accept or reject the whole thing in one pass.

**Non-Goals:**

- No compiler, runtime, or reference library is produced by this change.
- No commitment to a specific model vendor, SDK, or trace storage backend.
- No commitment to a specific concrete grammar beyond what the conversation's examples already imply; the capability specs fix semantics and the surface additions, not every token.
- No standard-library completeness. The stdlib capability fixes the shape of a primitive and the first set that must exist; later changes may extend it.
- No performance targets. Latency, throughput, and cost ceilings are deferred to implementation changes.
- No reimplementation of Python tooling that already works. The `tooling` capability is an overlay on top of pyright/pylance/debugpy/ruff, not a replacement.

## Decisions

### D1. Determinism is enforced by a replay-first execution model, not by making model calls deterministic

Every nondeterministic observation produces a `(call_id, inputs_hash, verdict, provenance)` row in a run log. Re-executing the same program with the same run log short-circuits those observations to their recorded values; executing without a log calls the model or the side-channel. Seeds and temperature are recorded alongside the verdict but are not the guarantee — the log is.

**Alternatives considered:** Require `temperature=0` everywhere (brittle across vendors and drifts across model versions). Prove determinism via constrained decoding (works for structured outputs, not for `judge`). Use a prompt-cache (saves cost but doesn't guarantee replay across cache evictions).

### D2. Semantic types are checked by validators + optional model calls, not by the parser

`Email` is a validator-backed type (regex + MX check). `Sentiment<Negative>` is a model-backed type whose check is a `judge` call. `SafeSQL` is a hybrid (parser + policy check). The type system records which mode applies and makes the cost visible at the call site. Semantic checks are memoized on `(type, value_hash, model_id)` so they participate in the replay log in D1.

**Alternatives considered:** Fold semantic types into refinement types with SMT (too heavy; excludes most useful predicates). Make every semantic type a runtime assertion without memoization (replays become nondeterministic again; blows cost budget).

### D3. Nous is a superset of Python delivered as a compiler + runtime library

Nous is **not** a standalone language with its own grammar, module system, or ecosystem. Nous is a superset of Python: every (nearly every) valid Python construct is valid Nous. Nous adds surface syntax only where agent semantics genuinely earn new keywords — `agent`, `semantic type`, semantic control flow, `parallel for`, exhaustive `match`, `Answer[T]` unwrap-check. The Nous compiler elaborates these constructs into plain Python plus calls into the Nous runtime library. The compile target is Python, so Python's entire ecosystem (pyright/pylance, ruff, black, pytest, pdb, pip/poetry/uv, Jupyter, VSCode) is inherited unchanged. The analog is TypeScript→JavaScript: a language that extends the host, compiles to the host, inherits the host's tooling, and uses the compiler (not runtime bans) to enforce the new semantics.

**Alternatives considered:** Standalone language with `.nous` as its own grammar and module system (loses the Python ecosystem; incurs the training-data starvation that killed Eve/Ink/Dark). Pure library on top of Python without new syntax (loses the compile-time enforcement of agent-primitive shape — a decorator cannot statically require `normalize`+`validate` on a semantic type, nor make semantic branches syntactically distinguishable, nor refuse `x.value` without an unwrap site). Subset of Python with no additions (loses the agent-primitive value proposition — the primitives need language-level status to be grep-able, type-checkable, and compiler-enforceable).

### D4. Agents, actors, and parallelism share one object model

The `agent` keyword declares a class whose `__init__` first statement is its system prompt, whose fields are long-lived memory, and whose methods are skills executed under the system prompt. An instance with persisted memory and an inbox/outbox is an actor. `parallel for` dispatches method calls across agents. There is no separate "actor system" or "multi-agent framework" layered on top. This keeps the agent-primitive surface honest — long-lived state is a language concern, not a library concern.

**Alternatives considered:** Separate `agent` and `actor` declarations (doubles the vocabulary with no corresponding gain). Make agents a decorator on plain Python classes (loses parser-enforced structure — a decorator cannot reject inheritance or reject ordinary fields on an agent class).

### D5. The tooling capability is specified as observable behavior over inherited Python tools, not as a bespoke tool

`tooling` fixes what a debugger experience must show (step over a semantic branch, inspect the verdict, replace it, re-run), what a trace viewer must render (the run log from D1, filterable by call site and type), and what a cost profiler must produce (per-call-site and per-run budgets with attribution). It does not pin a UI. Rather than reimplement, the capability REQUIRES Nous's tool experiences to be delivered as plugins/overlays on top of pyright/pylance, debugpy, and ruff.

**Alternatives considered:** Build a bespoke LSP/debugger/linter (reinvents years of Python-ecosystem work; starves adoption). Defer tooling to "after v1" (shipping a language without specifying the debugger is how prior-art languages died).

### D6. Determinism is produced by a toolchain, not by the runtime alone

Determinism is a property of the composition of three things: (a) a compiled artifact that carries a stable call-id map assigned at build time by the Nous compiler, (b) a determinism linter that rejects source patterns the runtime cannot make replayable, (c) a run-log store with a fixed on-disk format that every tool in the chain reads and writes identically. The `toolchain` capability fixes these three artifacts and the CLI surface that produces and consumes them (`nous build`, `nous run`, `nous replay`, `nous diff`, `nous compact`, `nous attest`). The runtime capability from D1 is the *behavior* under replay; the toolchain is the *mechanism* that makes replay reach the runtime with the right inputs. Splitting them is what lets a program's determinism be auditable by a party that does not trust the runtime — the same compiled artifact plus the same run log must replay identically on any conforming toolchain.

**Alternatives considered:** Fold the toolchain into the runtime (collapses the audit seam). Fold it into `tooling` (confuses observability tools with the artifacts the whole language depends on). Leave the CLI unspecified (guarantees cross-implementation incompatibility — the exact failure the conversation calls out).

### D7. Nondeterministic Python APIs are recorded, not banned

Python APIs whose output the runtime can observe — `time.time`, `random.*`, `uuid.uuid4`, `os.urandom`, env reads, file reads, network reads, subprocess output — are **recorded on first run and replayed from the log**, treated identically in kind to a `judge` verdict. The compiler's reject-list is small and principled: only Python patterns the runtime cannot record around (`exec`/`eval`/dynamic `compile`/dynamic `__import__`, multithreading/`multiprocessing`, reassigning `sys.modules` or the recording hooks themselves, `ctypes` without declared wrapping, raw `subprocess` without a declared tool). Everything else runs. The run log distinguishes `kind=semantic` from `kind=side_channel` so audit tooling can filter without losing the full record.

**Alternatives considered:** Ban nondeterministic Python APIs via a strict subset (drives up adoption cost; linter has to say no to common idioms). Allow all Python including multithreading via scheduler recording à la `rr` (massive engineering investment; out of scope). Only record semantic calls and ignore side-channels (replay drifts whenever a timestamp or RNG seed changes; invalidates D1).

### D8. The reference implementation is Rust for the compiler and CLI, Python for the runtime and stdlib, TypeScript for the LSP plugin, and Python for the debugpy extension

This decision scopes only the **reference implementation** of Nous. The capability specs in this change describe observable behavior; a conforming implementation MAY choose different languages. The decision is recorded here so that implementation changes have a starting point and reviewers can judge the engineering feasibility of the capability contract.

The reference compiler and CLI (`nous build/run/replay/diff/compact/attest/lint/test/install`) are written in **Rust**, extending Astral's `ruff_python_parser` to cover the Nous additions (`agent`, `semantic type`, semantic `if`/`while`/`for`, `parallel for`, `with wrapping(...)`) and emitting plain Python plus `.pyi` stubs and source maps per the `compiler` capability. A single binary ships via GitHub Releases, a Homebrew tap, and a PyPI wheel that bundles the binary — the ruff/uv distribution pattern — so `nous build` works before the user has a Python environment set up.

The reference runtime (`nous.runtime`) and standard library (`nous.std`, `nous.std.test`) are written in **Python** because they are imported directly from the emitted `.py` modules under CPython. Hot paths (log serialization, hashing, the parallel scheduler) MAY be moved behind PyO3 bindings in later implementation changes without disturbing the Python-visible surface.

The reference LSP overlay from D5 is a **TypeScript** plugin for pyright/pylance that consumes the compiler's `.pyi` output. The reference debugger is a **Python** debugpy adapter extension. Editor syntax highlighting ships as a tree-sitter grammar generated from a JavaScript grammar file.

**Alternatives considered:** Python everywhere (fast to v0 and lets the compiler reuse LibCST or parso; the parser and CLI become the bottleneck as projects scale — ruff and uv are the cautionary comparisons for Python-based tools rewritten in Rust under real workloads). Go for the compiler (viable; `typescript-go` demonstrates the scale, but the Python-parser crate ecosystem is thinner than Rust's and rebuilding what `ruff_python_parser` already provides is wasted motion). Self-host the Nous compiler in Nous (a stunt — Nous's additions exist to make model-facing code safer, and a compiler has no semantic calls to benefit from them).

## Risks / Trade-offs

- **Risk:** The semantic-type memoization key in D2 is value-hash-based; two semantically identical inputs with different representations (e.g. whitespace, casing) hash differently and re-call the model. → Mitigation: the `type-system` spec requires a normalization function per semantic type; unnormalized inputs are a type error, not a cache miss.
- **Risk:** The replay log in D1 can grow large on long-running actors, and recording side-channels (D7) adds to the volume. → Mitigation: the `runtime` spec requires log segmentation and a compaction contract; the stdlib primitive `satisfies` publishes checkpoints; non-semantic side-channels can be routed to a compact per-run blob store rather than the main log.
- **Risk:** The compiler's reject-list (D3+D7) is a surface area that must be maintained as Python evolves. → Mitigation: the `compiler` capability fixes the rules by kind (not by name), so new Python APIs in the same kind are covered by the existing rule.
- **Risk:** The Python-superset framing means Nous programs can call into any `pip install` library, including libraries that smuggle nondeterminism (random seeds inside a C extension). → Mitigation: the `python-compat` capability requires a declared seam (`from python import X with wrapping(...)`) for modules the recorder cannot instrument; unwrapped imports of such modules are a build error.
- **Trade-off:** Fixing eight capabilities up front rather than evolving them from one is heavier for this bootstrap change but cheaper for every later change (no re-slicing of capability boundaries mid-flight).
- **Trade-off:** Compiling to Python buys ecosystem inheritance at the cost of running under CPython's semantics, including its GC, GIL, and import timing. Nous programs are bounded by Python's performance envelope. Acceptable for agent workloads; would be wrong for CPU-bound numerics.

## Open Questions

- What is the exact shape of the stdlib's `ask_user` primitive when Nous is embedded (no terminal, no I/O channel)? Fixable in a later stdlib change without disturbing the other capabilities.
- How are run logs from D1 shared across machines for distributed replay? The `runtime` spec can defer this to an implementation change; the single-machine contract is what this bootstrap pins.
- Which initial model vendor the reference runtime targets. The capability specs are vendor-neutral; the choice lives in a later implementation change.
- Which Python version floor the reference compiler accepts. The specs assume 3.11+ for `match`; a later change may raise the floor.
