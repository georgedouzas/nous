# Design

## Context

See [proposal.md](proposal.md) for motivation. This change delivers the first runnable artifact against any capability contract fixed by [`bootstrap-nous-language`](../bootstrap-nous-language/). It implements only the `compiler` capability and deliberately leaves the `runtime`, `stdlib`, `tooling`, and `python-compat` capabilities for named successor changes. The bootstrap change is NOT archived at the time this change lands; its requirements are the behavioral baseline that this v1 narrows.

Two forces shape the v1 scope:

- **Downstream unblocking.** Every other capability in the bootstrap depends on something the compiler emits — the runtime needs the compiled artifact and its call-id map; the stdlib needs the elaboration pattern for `nous.std` call sites; the tooling overlay needs the `.pyi` stubs; the toolchain needs the artifact format. The v1 compiler must emit all four output kinds, even if its surface coverage is incomplete.
- **Reviewability.** The full bootstrap `compiler` capability spans eight requirements covering a Python superset, semantic control flow in three shapes (`if`/`while`/`for`), semantic types in three modes, declared Python-import wrappings, decorator composition checks, and incremental compilation. Attempting all of this in one change produces an un-reviewable first compiler. v1 picks the smallest slice of the surface that still exercises every output kind end-to-end.

## Goals / Non-Goals

**Goals:**

- Ship a Rust binary that compiles a `.nous` source containing the v1 surface subset and emits the full set of per-module outputs plus a single compiled artifact.
- Honor the bootstrap `compiler` behavioral contract on every requirement it covers; narrow it only by refusing out-of-v1-scope surface with a clear "deferred" error.
- Fix the on-disk shape of the `.py`, `.pyi`, source-map JSON entry, and compiled artifact so later changes can consume them without renegotiating formats.
- Keep the reject-list the five literal AST patterns the bootstrap `python-compat` spec enumerates — no "almost" matches, no name-based heuristics beyond those five.

**Non-Goals:**

- No `nous.runtime` Python package. The emitted `.py` imports it, but implementing it is a separate change.
- No hybrid-mode or validator-mode semantic types. Judged mode exercises the full `Answer[T]` + call-id + run-log plumbing; the other two modes add validator plumbing without changing the compiler-to-runtime seam.
- No semantic `while` or semantic `for`. Semantic `if` already exercises the branch-recording path; the loop forms add budget and iteration-key plumbing that can be added later without disturbing v1's call-id scheme.
- No `from python import X with wrapping(...)` parsing. The grammar extension depends on side-channel registry plumbing in the `python-compat` capability that v1 does not yet have.
- No parallel compilation workers, no cross-module incremental cache, no deduplication of emitted modules. The v1 cache is one hash per module; cache coordination is a later change.
- No performance targets. The v1 compiler must terminate in reasonable time on the bootstrap corpus; measured latency ceilings land with the toolchain capability.

## Decisions

### D1. The v1 compiler is a Rust binary extending `ruff_python_parser`

This narrows bootstrap design decision [D8](../bootstrap-nous-language/design.md). The v1 compiler is a single Rust crate that depends on Astral's `ruff_python_parser` and `ruff_python_ast` crates, extends the grammar with the Nous additions by forking the parser's statement-start keyword table, and reuses ruff's AST data model for everything that is already Python. Elaboration walks the extended AST and lowers Nous-added nodes to plain-Python subtrees that reference `nous.runtime` symbols.

**Alternatives considered:** Vendor a trimmed copy of `ruff_python_parser` so v1 can diverge freely (loses upstream parser fixes; raises maintenance cost from the first day). Write a standalone Nous parser from scratch in Rust (duplicates thousands of lines of Python-grammar logic already battle-tested in ruff). Build the v1 compiler in Python on LibCST or parso (lets v1 ship faster, but the bootstrap D8 decision already names Rust for the reference compiler and the parser-rewrite cost is deferred, not avoided; paying it in v1 is cheaper than paying it in v2).

### D2. The v1 compiler accepts a surface subset, not the full bootstrap surface

The v1 accepted surface is the smallest subset that exercises every output kind end-to-end: `agent` classes (for parser-enforced structure), judged-mode `semantic type` (for the semantic-check call seam), semantic `if`/else (for the recorded-branch call seam), `parallel for` (for the concurrent-dispatch seam), exhaustive `match` on a tagged semantic type (for the compile-time exhaustiveness check), and `Answer[T]` unwrap-check (for the per-access static check). Hybrid/validator-mode semantic types, semantic `while`/`for`, and `with wrapping(...)` imports are out of v1 scope.

Out-of-v1-scope surface MUST fail the build with a dedicated "deferred in v1" rule id naming the successor change that will land it, not a generic parse error. The v1 reject-list contains the five bootstrap `python-compat` uncontainable patterns PLUS these deferred-surface rules; both kinds of rejection surface in the same CLI format so later changes can delete the deferred-surface rules without touching unrelated code.

**Alternatives considered:** Accept the full bootstrap surface and leave out-of-scope paths unimplemented (produces silent elaboration gaps — a `semantic while` would parse but emit broken Python). Accept only `agent` + `Answer[T]` (not enough coverage to validate the compiler-to-runtime seam for the semantic-call path).

### D3. Call-ids are a deterministic function of `(module path, structural path)`

The bootstrap `compiler` spec requires stable call-ids across builds and across non-semantic edits. The v1 scheme computes each call-id from two parts: the module's fully-qualified Python path (e.g. `app.inbox`) and a structural path within the module describing the node's position (e.g. `ClassDef[Support].FunctionDef[triage].If[0].condition`). The structural path uses AST-node kind plus declared-name where available and ordinal index otherwise, so renaming an unused local or reflowing whitespace does not shift the path. The pair is hashed to a short identifier; the v1 hash function and length are tasks.md detail.

**Alternatives considered:** Hash the source span (breaks on whitespace changes — fails the "survives non-semantic edits" bootstrap scenario). Hash the full source text of the enclosing function (breaks on any edit inside the function). Content-address the AST subtree rooted at the call site (robust but makes call-ids opaque under rename — moving a semantic `if` by one line shifts its subtree hash because the parent AST changes).

### D4. Emission is per-file plus one artifact bundle

Every `.nous` source produces three sibling outputs — a `.py` module, a `.pyi` stub, and a source-map JSON entry. A single `nous build` invocation also produces one compiled-artifact file bundling the call-id map for the whole build. `--emit=python-only` skips the bundle but still writes the three per-file outputs. The per-file outputs are the contract consumed by Python tools (pyright, pdb, debugpy); the bundle is the contract consumed by the runtime capability.

**Alternatives considered:** Emit a single artifact containing everything, with no per-file sidecar outputs (breaks `--emit=python-only` inspection; forces the runtime to unpack a bundle to feed pyright). Emit only `.py` + `.pyi` and derive the bundle at `nous run` time (collapses the audit seam from bootstrap design D6 — the artifact must be the thing that gets attested).

### D5. The reject-list is five literal AST pattern matches

The bootstrap `python-compat` capability enumerates five uncontainable Python patterns. v1 implements each as a literal AST-pattern match in Rust, not a name-based heuristic over source text. The five patterns are: (a) `exec` / `eval` / dynamic `compile(...)` / `__import__(...)` with non-literal argument; (b) direct use of `threading.Thread`, `concurrent.futures.ThreadPoolExecutor`, or any `multiprocessing` symbol; (c) assignment to `sys.modules` or to any `nous.runtime` recording hook; (d) `ctypes` use without a declared wrapping (v1 rejects all `ctypes` use, since wrapping is deferred); (e) `subprocess.*` not routed through a declared tool (v1 rejects all `subprocess.*` use, since tool declarations are deferred).

v1 does NOT attempt heuristic detection of smuggled nondeterminism (random seeds inside a C extension, etc.). Those risks are covered later by the `python-compat` recording hooks and the `with wrapping(...)` seam. v1 only rejects the literal patterns.

**Alternatives considered:** Ship a configurable reject-list (opens an escape hatch the bootstrap design rules out). Expand the reject-list to every Python construct whose nondeterminism the runtime does not yet record (couples the compiler's acceptance set to the runtime's recording coverage — the opposite of the bootstrap D7 "record-not-ban" decision).

### D6. The v1 incremental cache is module-level, keyed by source content hash

A build caches, per module, a tuple of `(source content hash, emitted .py, emitted .pyi, source-map entry, call-id assignments)`. On the next build, each module whose source hash matches the cache entry reuses its cached outputs and its cached call-id assignments. A module whose source hash changes is recompiled, and the recompilation MAY re-run downstream dependents in later changes — v1 does not implement downstream invalidation and over-recompiles conservatively (if any module changed, the artifact bundle is rebuilt from scratch).

**Alternatives considered:** No cache at all (fine for v1 but gets removed by the first tasks.md task that touches `nous build` latency). Cross-module dependency tracking (adds a dependency graph the v1 compiler does not need, since over-recompilation is correct — just slower).

## Risks / Trade-offs

- **Risk:** Forking `ruff_python_parser`'s keyword table to add `agent`, `semantic`, `parallel`, and `match`-as-statement rebase cost grows as ruff evolves. → Mitigation: pin a specific ruff workspace revision and track it explicitly in tasks.md; raise the floor only when a ruff change requires it.
- **Risk:** The `(module path, structural path)` call-id scheme assigns different ids to two semantic branches that differ only in indentation of surrounding non-semantic code if the AST shape changes (e.g. inserting a surrounding `with` block). → Mitigation: tasks.md includes a call-id stability test corpus with the non-semantic-edit cases enumerated; call-id drift against that corpus fails the test suite.
- **Risk:** Users write a semantic `while` or `with wrapping(...)` and hit a "deferred in v1" error with no path forward. → Mitigation: the deferred-surface error message names the successor change by title.
- **Trade-off:** v1 over-recompiles when any module changes. Acceptable because the bootstrap corpus is small; cross-module invalidation is a later change.
- **Trade-off:** v1 ships a compiler whose output cannot yet execute (the `nous.runtime` package does not exist). Reviewable but not yet end-to-end testable against real workloads. Acceptable because the runtime MVP is the natural successor change and the compiler's output format is the contract it will implement against.

## Open Questions

- Which exact ruff workspace revision v1 pins. Deferred to tasks.md.
- Whether `--emit=python-only` should also skip `.pyi` emission or only skip the artifact bundle. v1 picks "skip bundle only" so pyright can still consume the per-file outputs; revisit if users want a truly Python-only view.
- Whether the source-map format is JSON-per-file or a single JSON-per-build. v1 picks per-file for simplicity; the toolchain capability may later consolidate.
