# Tasks

## 1. Project scaffold

- [ ] 1.1 Create a Rust workspace at `compiler/` with a single binary crate `nous-build`; pin a specific `ruff_python_parser` + `ruff_python_ast` revision in `Cargo.toml` and record the revision in [design.md](design.md) under "Open Questions".
- [ ] 1.2 Add a CLI entrypoint that exposes `nous build [--emit=python-only] <path>` and prints the resolved flags; verify by running `nous build --help` and confirming both the subcommand and the flag appear.
- [ ] 1.3 Add a fixtures tree at `compiler/tests/fixtures/` seeded with one pure-Python `.nous` file and one `agent`-only `.nous` file; verify by running the binary on each and confirming exit zero.

## 2. Parser extension

- [ ] 2.1 Fork the ruff parser's statement-start keyword table to recognize `agent`, `semantic`, and `parallel` as statement starters; verify by adding a parser unit test that parses each keyword without a syntax error.
- [ ] 2.2 Parse `agent Name:` into a Nous-specific AST node wrapping the ruff `ClassDef` body; verify by unit test that reads back the Nous AST and confirms the first `__init__` statement is captured as the system-prompt docstring.
- [ ] 2.3 Parse `semantic type Name(args) checked by:\n    judged: "..."` into a Nous-specific AST node; verify by unit test confirming `judged` mode and the predicate string are both captured.
- [ ] 2.4 Parse `semantic if <subject> is <SemanticType>(args):` with an else branch into a Nous-specific AST node; verify by unit test confirming the subject, the semantic type, and both arms are captured.
- [ ] 2.5 Parse `parallel for <var> in <iter>:` into a Nous-specific AST node; verify by unit test confirming the loop variable, iterable, and body are captured.
- [ ] 2.6 Reuse the ruff `match` parser for exhaustive-match sources; verify by unit test that an exhaustive match on three literal patterns parses to a ruff `Match` AST node unchanged.

## 3. Reject-list and deferred-surface rules

- [ ] 3.1 Implement each of the five uncontainable Python patterns as a literal AST pattern match returning a rule id; verify by one fixture per pattern, each confirming `nous build` exits non-zero and names the rule id.
- [ ] 3.2 Implement a deferral rule for hybrid-mode and validator-mode `semantic type`; verify by one fixture per mode confirming the error names the deferral rule id and a successor change.
- [ ] 3.3 Implement a deferral rule for semantic `while` and semantic `for`; verify by one fixture per form confirming the error names the deferral rule id and a successor change.
- [ ] 3.4 Implement a deferral rule for `from python import X with wrapping(...)`; verify by one fixture confirming the error names the deferral rule id and a successor change.
- [ ] 3.5 Confirm no reject-list rule fires on an ordinary metaclass/descriptor/context-manager/decorator/generator/async fixture; verify by one passing fixture per Python construct.

## 4. Call-id assignment

- [ ] 4.1 Implement structural-path computation (AST-node kind + declared name or ordinal index) for every semantic call site; verify by a unit test printing the structural path of each semantic call site in a two-function two-branch fixture.
- [ ] 4.2 Hash `(module path, structural path)` into a stable short call-id; verify by a unit test confirming two builds of the same source produce bit-identical call-ids.
- [ ] 4.3 Add a call-id stability test corpus covering the three non-semantic edit cases (blank line insertion, whitespace reflow, unused-local rename); verify by a test asserting every semantic call site keeps its prior call-id after each edit.

## 5. Elaboration to Python 3.11

- [ ] 5.1 Elaborate `agent Name:` into `@nous.runtime.agent\nclass Name:` preserving the docstring verbatim; verify by comparing emitted `.py` to a golden file for the agent-only fixture.
- [ ] 5.2 Elaborate judged-mode `semantic type` into a `nous.runtime.register_semantic_type(...)` call naming the judged predicate; verify by golden-file comparison.
- [ ] 5.3 Elaborate `semantic if` into `nous.runtime.semantic_branch(call_id=..., subject=..., predicate=...)` with the compile-time-constant call-id; verify by golden-file comparison.
- [ ] 5.4 Elaborate `parallel for` into `nous.runtime.parallel_for(call_id=..., iterable=..., body=...)`; verify by golden-file comparison.
- [ ] 5.5 Elaborate exhaustive `match` unchanged (preserve the match-case structure in the emitted Python); verify by golden-file comparison.
- [ ] 5.6 Reject every `.value` access on an `Answer[T]`-typed expression outside `match` destructuring or `.unwrap()`; verify by one fixture per rejection site and one accepting fixture using `match`.
- [ ] 5.7 Document the complete elaboration mapping in a Rust doc-comment header at the elaboration module's top so later changes can audit it; verify by running `cargo doc` and confirming the mapping renders.

## 6. Per-source outputs

- [ ] 6.1 Emit `<name>.py` next to every accepted `<name>.nous` source; verify by running the binary on the fixture tree and confirming each `.py` exists and parses under `python3.11 -m py_compile`.
- [ ] 6.2 Emit `<name>.pyi` with Nous-added types surfaced for pyright; verify by running pyright against the emitted `.pyi` set and confirming it reports Nous-added types with correct signatures and does not import `nous.runtime` at check time.
- [ ] 6.3 Emit a source-map JSON entry per source linking every emitted `.py` line back to a `.nous` origin line; verify by a unit test checking line coverage against the emitted `.py`'s line count.

## 7. Compiled-artifact bundle

- [ ] 7.1 Emit a single compiled-artifact file per `nous build` carrying the call-id map for the whole build; verify by a test that unpacks the artifact and confirms every semantic call site in the fixture tree appears in the map.
- [ ] 7.2 Skip the artifact bundle under `--emit=python-only` while still writing all per-source outputs; verify by one test per flag confirming the bundle's presence or absence.

## 8. Incremental cache

- [ ] 8.1 Compute and persist a per-module source content hash under a `.nous-cache/` directory; verify by inspecting the cache after a build and confirming one entry per source.
- [ ] 8.2 Reuse cached `.py`, `.pyi`, source-map entry, and call-id assignments when the source hash matches; verify by a timed rebuild test confirming unchanged modules are not re-elaborated.
- [ ] 8.3 Recompile a module whose source hash changed and rebuild the artifact bundle from scratch; verify by editing one fixture and confirming the module is re-elaborated and the artifact bundle is rewritten.

## 9. Validation handoff

- [ ] 9.1 Run `openspec validate implement-compiler-mvp --strict` and confirm no errors or warnings.
- [ ] 9.2 Run `openspec show implement-compiler-mvp` and confirm the printed summary lists proposal, design, the `compiler` delta spec, and this tasks file.
- [ ] 9.3 Record the title of the next implementation change — the `nous.runtime` Python package that consumes this compiler's artifact and per-source outputs — in one bullet below.

## 10. Successor implementation changes

- [ ] 10.1 Capture the successor title for the `nous.runtime` MVP (one bullet below).
