# Tasks

## 1. Project scaffolding

- [ ] 1.1 Create `tools/pyright_plugin/` with a TypeScript project skeleton (`package.json`, `tsconfig.json`, `src/`, `tests/`); verify by running `npm install` and `npx tsc --noEmit` and confirming both exit zero.
- [ ] 1.2 Create `src/nous/debugpy_extension/` with a Python package skeleton (`__init__.py`, entry-point declaration in `pyproject.toml`, `tests/`); verify by running `python -m pip install -e .` from the repo root and confirming the `nous.debugpy_extension` entry point is discoverable via `importlib.metadata.entry_points()`.
- [ ] 1.3 Pin a supported pyright floor in `tools/pyright_plugin/package.json` and a supported debugpy floor in `pyproject.toml`; verify by running `npm ls pyright` and `pip show debugpy` and confirming the installed versions meet the declared floors.

## 2. LSP plugin — `.pyi` ingestion (satisfies "The LSP plugin loads the compiler-emitted `.pyi` set")

- [ ] 2.1 Implement workspace discovery that locates the `.pyi` directory emitted by `nous build`; verify by a unit test that points the plugin at a fixture workspace with a known `.pyi` set and asserts the discovered path.
- [ ] 2.2 Pass the discovered `.pyi` set to pyright via the plugin's init hook; verify by an integration test that hovers over an `Answer[T]` symbol in a fixture `.nous` file and asserts pyright resolves the type.
- [ ] 2.3 Emit a diagnostic naming the missing `.pyi` directory when `nous build` has not been run; verify by an integration test on a workspace with no `.pyi` output and assert the diagnostic text and remediation command.

## 3. LSP plugin — hover (satisfies "The LSP plugin returns hover info with declared return type, cost, and permissions")

- [ ] 3.1 Parse cost annotations from the compiler-emitted `.pyi` and the `nous.std` manifest into the plugin's hover cache; verify by a unit test over a fixture `.pyi` and manifest pair.
- [ ] 3.2 Parse permission annotations from `@requires(...)` as serialized in the `.pyi`; verify by a unit test over a fixture `.pyi` with multiple permission sets.
- [ ] 3.3 Emit the hover payload on a semantic call site containing type, declared cost (tokens / wall-clock / USD), and declared permissions; verify by an integration test that hovers over a `judge(...)` call and asserts every field.
- [ ] 3.4 Emit the hover payload on a user-declared `@budget(...)`-decorated method; verify by an integration test on a fixture `.nous` with a declared budget and assert the rendered cost fields.

## 4. LSP plugin — diagnostics streaming (satisfies "The LSP plugin streams determinism-linter diagnostics on save")

- [ ] 4.1 Wire the plugin's `onSave` handler to spawn `nous build --diagnostics --json` for the saved file; verify by a unit test that stubs the child process and asserts the spawned argv.
- [ ] 4.2 Project `nous build`'s JSON diagnostic output into LSP `Diagnostic` objects carrying file, line, column, and matched rule id; verify by a unit test over a fixture diagnostic payload with multiple rule ids.
- [ ] 4.3 Debounce save events to at most one invocation per 250 ms per file and cancel in-flight invocations on a second save; verify by a unit test that fires two saves within 100 ms and asserts exactly one invocation.
- [ ] 4.4 Forward projected diagnostics to pyright's diagnostics channel without reimplementing any rule logic in the plugin; verify by a code-review task that grep-checks `src/` for rule-id strings beyond the allowlist of projection and display code paths.

## 5. Debugger extension — installation and DAP surface (satisfies "The debugger extension installs over debugpy and speaks DAP")

- [ ] 5.1 Register the `nous.debugpy_extension` as a debugpy adapter extension via a declared entry point; verify by launching debugpy with the extension installed and asserting the extension's log line appears.
- [ ] 5.2 Declare the `nous.stepOverSemantic` and `nous.loadRunLog` operations in the extension's DAP capabilities response; verify by connecting a DAP test client, requesting capabilities, and asserting both operation names appear.
- [ ] 5.3 Smoke-test the extension against VSCode's bundled debugpy and against the latest released debugpy in CI; verify by two CI jobs that each attach, launch a fixture Nous program, and assert the extension is active.

## 6. Debugger extension — step-over (satisfies "Step-over at a semantic call pauses immediately after return" and "The debugger exposes verdict, provenance, confidence, and cost on the stopped frame")

- [ ] 6.1 Resolve a semantic call site to its return-site line in generated Python via the compiler-emitted source map; verify by a unit test over a fixture source map with multiple semantic calls.
- [ ] 6.2 Place a one-shot debugpy breakpoint at the resolved return-site line and remove it after first hit; verify by an integration test that step-overs a `judge(...)` call and asserts the breakpoint is cleared on the second encounter.
- [ ] 6.3 Attach a `Semantic` DAP scope to the stopped frame carrying `verdict`, `provenance`, `confidence`, `cost.declared`, and `cost.consumed` read from the run-log entry for the paused `call_id`; verify by an integration test that step-overs a semantic call and reads every field from the DAP scopes response.
- [ ] 6.4 Fall back to the generated `.py` line and emit a DAP output-event warning when the source map lacks an entry for the return site; verify by an integration test on a fixture with a deliberately truncated source map.

## 7. Debugger extension — run-log loading (satisfies "The debugger loads a run log and exposes each entry by call id")

- [ ] 7.1 Implement the `nous.loadRunLog` DAP command accepting a path argument; verify by a unit test that calls the handler with a fixture run-log path and asserts the parsed entry count.
- [ ] 7.2 Index loaded entries by `call_id` and expose each entry as a DAP `source` reference resolved through the compiler-emitted source map; verify by an integration test that loads a fixture log and asserts each entry's `source.path` matches the originating `.nous` file.
- [ ] 7.3 Mark entries with no source-map entry with a `missingSourceMap` hint instead of a file path; verify by an integration test on a run-log entry whose `call_id` is deliberately absent from the source map.
- [ ] 7.4 Confirm the loaded entry's `call_id` matches the stopped frame's `call_id` after a step-over on the same call site; verify by a combined integration test that first records a run, then loads the log, then step-overs the recorded call site.

## 8. Cross-artifact verification

- [ ] 8.1 Run the determinism-linter diagnostic streaming end-to-end (LSP plugin invoked by a VSCode harness against a fixture `.nous` file with a known reject-list violation) and confirm the diagnostic appears at the correct file:line:column with the expected rule id.
- [ ] 8.2 Run a semantic-call step-over end-to-end (debugger extension attached to a running Nous program) and confirm the `Semantic` scope's fields match the run-log entry for the same `call_id`.
- [ ] 8.3 Run `openspec validate implement-tooling-overlays --strict` and confirm the command reports success with no scenario, purpose, or coverage warnings.

## 9. Packaging and release

- [ ] 9.1 Build the LSP plugin as an npm package and publish a dry-run artifact under `tools/pyright_plugin/dist/`; verify by inspecting the artifact's `package.json` for the pinned pyright floor.
- [ ] 9.2 Build the debugger extension as a Python wheel; verify by running `python -m build` and confirming the resulting wheel exposes the `nous.debugpy_extension` entry point.
- [ ] 9.3 Record the two artifacts' install commands in a short README for each tree; verify by a code-review task that both READMEs instruct the user to run the exact commands tested in sections 1.1 and 1.2.

## 10. Deferred-scope stewardship

- [ ] 10.1 Open a tracking entry per deferred surface named in [design.md](design.md) D-T8 (trace viewer UI, cost profiler UI, verdict replacement + re-run, inline cost rendering, run-log overlay on active source, debugger permission enforcement) and record the title of each follow-up change; verify by listing each tracked follow-up here.
- [ ] 10.2 Confirm none of the deferred surfaces appear as a requirement in `specs/tooling/spec.md` of this change; verify by grep-checking for the deferred surface names and confirming matches only in the Purpose preamble.

## Workflow follow-up

- Archive this change via `openspec archive implement-tooling-overlays` once the v1 artifacts pass their acceptance tests and the deferred-scope tracking entries exist.
- After archive, open the first follow-up change recorded in section 10.1 to begin unblocking the remaining bootstrap `tooling` requirements.
