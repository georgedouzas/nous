# Acceptance Gates

Twelve gates the five v1 implementation changes must satisfy before archive. Each gate names its measurable criterion, the implementation change that owns it, and the shell command that evaluates it. Skeleton — bodies land with the acceptance change.

| ID | Criterion | Owner | Command |
|---|---|---|---|
| G-build | emitted `.py` parses under CPython 3.11+; `.pyi` passes pyright --strict | implement-compiler-mvp | `nous build examples/arxiv-triage/src -o dist/app.nxc && python -c "import ast; [ast.parse(open(p).read()) for p in dist_py]"` |
| G-run-fresh | 50-abstract run completes in under 180s and under $0.50 USD | implement-toolchain-cli | `nous run dist/app.nxc --input corpus.json --log runs/golden.log` |
| G-agreement | `Field` agreement with `truth.json` ≥ 80% | implement-runtime-core | `nous test tests/test_agreement.nous` |
| G-replay-free | replay against the golden log makes zero model-adapter calls, zero USD | implement-runtime-core | `nous run dist/app.nxc --log tests/logs/golden.log --replay` + mock-adapter counter assertion |
| G-incremental | adding one abstract triggers exactly N new semantic calls | implement-compiler-mvp | compare semantic-entry counts of two logs |
| G-diff-clean | `nous diff` reports zero disagreements between two identical-source runs | implement-toolchain-cli | `nous diff runs/a.log runs/b.log` (stubbed for v1) |
| G-sidechannel | side-channel log entries present for every time/random/uuid call | implement-python-compat-hooks | grep `kind=side_channel` in `tests/logs/golden.log` |
| G-budget-enforcement | lowering `@budget(usd=0.01)` raises `BudgetExceeded`; log is a valid prefix | implement-runtime-core | `nous run` + assert exception + `nous replay` on the prefix |
| G-exhaustive | removing one `case` branch of the exhaustive match fails `nous build` | implement-compiler-mvp | mutate + `nous build` + assert non-zero exit |
| G-unwrap | removing one `Answer[T]` unwrap-check fails `nous build` | implement-compiler-mvp | mutate + `nous build` + assert non-zero exit |
| G-pyright-plugin | hover on a semantic call returns declared type, cost, permissions | implement-tooling-overlays | DAP/LSP snapshot test |
| G-debugpy | step-over on a semantic call exposes verdict/provenance/confidence/cost on the stopped frame | implement-tooling-overlays | DAP snapshot test |
