# Tasks

## 1. Corpus curation

- [ ] 1.1 Fetch 60 candidate abstracts from arXiv via its public API across six categories — ML (cs.LG), Systems (cs.OS), Theory (cs.DS), HCI (cs.HC), Security (cs.CR), Other (cs.GL) — with the raw count ≥ 10 per category, and commit the one-shot fetch script to `examples/arxiv-triage/scripts/refresh_corpus.py` with a pinned retrieval date; verify by committing the script and the raw fetched JSON to the repo and checking the arXiv ids are unique.
- [ ] 1.2 Reduce the 60 candidates to 50 by hand-picking 10 per category whose arXiv primary category is unambiguous, and commit the reduction as `examples/arxiv-triage/corpus.json` with each entry carrying `{arxiv_id, title, abstract, primary_category}`; verify by parsing the JSON and asserting six categories × 10 entries each.
- [ ] 1.3 Derive the ground-truth file `examples/arxiv-triage/truth.json` as a map from `arxiv_id` to the normalized Nous `Field` tag (one of `ML`/`Systems`/`Theory`/`HCI`/`Security`/`Other`); verify by asserting every corpus entry has exactly one truth entry.

## 2. Reference Nous program

- [ ] 2.1 Author `examples/arxiv-triage/src/types.nous` with pydantic models `Abstract`, `DatasetMetric`, and `TriageRecord`, plus the two semantic types `Field[ML|Systems|Theory|HCI|Security|Other]` and `Method[Empirical|Theoretical|Survey|Position]`, both judged-mode; verify by compiling this file alone with `nous build`.
- [ ] 2.2 Author `examples/arxiv-triage/src/agents.nous` with one `Classifier` agent whose docstring is its system prompt, exposing methods `classify_field(abstract) -> Answer[Field]`, `classify_method(abstract) -> Answer[Method]`, and `extract_dataset_metric(abstract) -> Answer[DatasetMetric]`; verify by parsing the file and asserting the parser accepts the agent form.
- [ ] 2.3 Author `examples/arxiv-triage/src/workflow.nous` with the entry function `triage(corpus: list[Abstract]) -> Answer[dict[str, list[TriageRecord]]]` that runs a `parallel for`, calls `classify_field` and `classify_method`, gates `extract_dataset_metric` behind a `semantic if method is Method[Empirical](abstract):`, and uses an exhaustive `match field:` over all six tags to bucket into per-field lists; verify by compiling the whole `src/` tree with `nous build examples/arxiv-triage/src -o examples/arxiv-triage/dist/app.nxc` and asserting exit zero.
- [ ] 2.4 Author `examples/arxiv-triage/nous.toml` with `[project]` pointing to `src/workflow.nous`, `[runtime]` with a pinned model and seed, `[budgets.run]` with `tokens=50_000` and `usd=0.50`, and empty `[dependencies]`; verify by `nous build` reading the manifest and respecting the budget scope on run.

## 3. Golden run log

- [ ] 3.1 Record a fresh `nous run` of the reference program against the committed corpus under the pinned model, write the log to `examples/arxiv-triage/tests/logs/golden.log`, and commit the log alongside the corpus; verify by asserting the log carries one `kind=semantic` entry per semantic call site per abstract and one `kind=side_channel` entry per `time.time`/`random.*`/`uuid.uuid4` call executed.
- [ ] 3.2 Replay the golden log and assert the mock adapter's invocation counter stays at zero; verify by running `nous replay examples/arxiv-triage/dist/app.nxc --log examples/arxiv-triage/tests/logs/golden.log` and confirming every entry reports `replayed`.

## 4. Tests

- [ ] 4.1 Author `examples/arxiv-triage/tests/test_agreement.nous` with a `@test` that runs `triage` on the committed corpus and asserts the `Field` classification agreement with `truth.json` is ≥ 80%; verify by running `nous test examples/arxiv-triage` once with the golden log present and confirming the test passes.
- [ ] 4.2 Author `examples/arxiv-triage/tests/test_replay_lock.nous` with `@test(replay="examples/arxiv-triage/tests/logs/golden.log")` that runs `triage` and asserts the result is non-empty; verify by confirming the test fails when any one call-id's recorded verdict is mutated and passes otherwise.
- [ ] 4.3 Author `examples/arxiv-triage/tests/test_budget_prefix.nous` that lowers `@budget(usd=0.01)` and asserts `BudgetExceeded` is raised and the written log is a valid prefix the replay harness can load; verify by inspecting the prefix log and confirming `nous replay` loads it and reports the truncation at the first missing entry.

## 5. Gates document

- [ ] 5.1 Author `examples/arxiv-triage/GATES.md` naming the twelve gates (G-build, G-run-fresh, G-agreement, G-replay-free, G-incremental, G-diff-clean, G-sidechannel, G-budget-enforcement, G-exhaustive, G-unwrap, G-pyright-plugin, G-debugpy), with each gate's measurable criterion, the capability that owns it, and the shell command that evaluates it; verify by grepping the file for each gate name and confirming the criterion sentence and shell command are present.
- [ ] 5.2 Confirm each of the five implementation changes owns at least one gate by reading `GATES.md` and tabulating owners; verify by listing each change and the gate names assigned to it, and by asserting the per-change count is ≥ 1 for every change.

## 6. CI wiring

- [ ] 6.1 Add `.github/workflows/acceptance-arxiv-triage.yml` that runs the twelve gate commands, each as a separate job, on every PR to `implement-compiler-mvp`, `implement-runtime-core`, `implement-toolchain-cli`, `implement-tooling-overlays`, `implement-python-compat-hooks`, and `acceptance-arxiv-triage`; verify by pushing an intentionally failing commit to each implementation change's branch and confirming the corresponding gate blocks the PR.
- [ ] 6.2 Scope the workflow so a PR to `implement-tooling-overlays` runs only the gates `implement-tooling-overlays` owns, skipping the others; verify by inspecting the workflow's `if:` conditions per job and asserting they key on the base branch or the PR's touched paths.

## 7. Documentation

- [ ] 7.1 Author `examples/arxiv-triage/README.md` that names the use case, the corpus, the ground-truth file, the twelve gates, and the supported Nous version range, and includes a getting-started command list (`nous install`, `nous build`, `nous run --input corpus.json`, `nous replay`, `nous test`); verify by reading the file once end-to-end and confirming a new maintainer could rerun the test bed from scratch.

## 8. Validation

- [ ] 8.1 Run `openspec validate acceptance-arxiv-triage --strict` and confirm it reports success.
- [ ] 8.2 Run `openspec show acceptance-arxiv-triage` and confirm the printed summary lists proposal.md, tasks.md, and the single `specs/toolchain/spec.md` delta.

## Workflow follow-up

- Archive this change via `openspec archive acceptance-arxiv-triage` only after all five implementation changes have archived and the twelve gates all pass on a clean checkout.
- A follow-up acceptance test bed should be proposed when any deferred surface lands — hybrid/validator-mode semantic types, `semantic while`/`for`, `with wrapping(...)`, filesystem/network side channels, `nous diff`/`compact`/`attest`, trace viewer, or verdict replacement.
