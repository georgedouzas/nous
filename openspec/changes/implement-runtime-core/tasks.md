# Tasks

## 1. Package scaffolding

- [ ] 1.1 Create the `src/nous/runtime/` Python package with an `__init__.py` that re-exports the public v1 surface (`Answer`, `call`, `semantic_check`, `parallel_for`, `exhaustive_match`, `require_unwrap`, `load_call_ids`, `budget`, `requires`, `NousError`, and the six semantic exception subclasses); verify by running `python -c "from nous.runtime import Answer, call, semantic_check, parallel_for, exhaustive_match, require_unwrap, load_call_ids, budget, requires, NousError"` and confirming exit 0.
- [ ] 1.2 Add `pyproject.toml` requiring `python_requires = ">=3.11"`, with the package build config and one dev-extras group for `pytest`; verify by `pip install -e .[dev]` on a 3.11 interpreter and by confirming install fails on a 3.10 interpreter.
- [ ] 1.3 Add a module-level Python version guard in `nous/runtime/__init__.py` that raises on import under Python < 3.11; verify with a 3.10 interpreter.

## 2. Core types and exceptions

- [ ] 2.1 Implement `Answer` as a `typing.NamedTuple` with fields `value`, `provenance`, `confidence` in that order; verify with a test that round-trips an instance and asserts `isinstance(a, tuple)`, `len(a) == 3`, and `0.0 <= a.confidence <= 1.0`.
- [ ] 2.2 Implement a `Provenance` named tuple carrying `call_site`, `inputs_hash`, `model_id`; verify with a unit test asserting the three fields.
- [ ] 2.3 Implement `NousError(Exception)` as the common base and the six subclasses — `Refusal`, `LowConfidence`, `Hallucinated`, `ToolTimeout`, `BudgetExceeded`, `ReplayDivergence` — each accepting `call_id`, `call_site`, `reason` as keyword-only attributes; verify with a parametrized test that raises each, catches via `except NousError`, and asserts the three attributes are populated.

## 3. Model adapter protocol and reference stub

- [ ] 3.1 Define `nous.runtime.adapters.ModelAdapter` as a `typing.Protocol` with method `judge(prompt, inputs, config) -> AdapterResult`; verify with a static-check test using `typing.get_type_hints` plus a runtime `isinstance(adapter, ModelAdapter)` check under `@runtime_checkable`.
- [ ] 3.2 Define `AdapterResult` as a named tuple with `verdict`, `confidence`, `provenance`, `model_id`, `cost`; verify with a construction test.
- [ ] 3.3 Implement the Anthropic-shaped reference stub at `nous.runtime.adapters.anthropic` with a `judge(...)` method that accepts a `fake_response` kwarg for tests and returns a deterministic `AdapterResult`; verify by importing and invoking the stub.

## 4. Run-log read/write layer

- [ ] 4.1 Implement a `LogEntry` dataclass covering the ten required fields (`call_id`, `kind`, `inputs_hash`, `verdict`, `provenance`, `confidence`, `model_id`, `cost`, `t_start`, `ancestry`) with a strict JSON encoder/decoder pair that rejects extra or missing keys; verify with round-trip tests and a test asserting a missing-key load raises a schema error naming the line and key.
- [ ] 4.2 Implement an append-only writer that opens the run-log file in `"a"` mode, writes one JSON line per entry, and flushes per entry; verify that three semantic calls produce three JSON lines in order and that no prior line is modified.
- [ ] 4.3 Implement a streaming reader that loads a prior log into an index keyed by `(ancestry, call_id)` plus a per-ancestry ordering list; verify by loading a fixture log and asserting lookup and ordering.

## 5. Record and replay dispatch

- [ ] 5.1 Implement `nous.runtime.call(call_id, fn, *args, **kwargs)` in record mode: compute `inputs_hash`, invoke the configured adapter via `fn`, wrap the return as `Answer`, append one `kind="semantic"` log entry; verify with a test asserting one entry is written and the returned object is an `Answer`.
- [ ] 5.2 Implement replay mode in `nous.runtime.call`: look up the entry by `call_id` under the current ancestry, compare `inputs_hash`, return the recorded verdict without invoking `fn`; verify with a test using a spy adapter that fails on invocation.
- [ ] 5.3 Implement strict-replay divergence: raise `ReplayDivergence` on missing entry, on `inputs_hash` mismatch, and on out-of-sequence `call_id`; verify with three parametrized tests, each asserting the exception's `call_id`, `call_site`, and `reason` fields.

## 6. Judged semantic check

- [ ] 6.1 Implement `nous.runtime.semantic_check(call_id, type, *args)` that reads the type's declared mode; for `judged` it calls the adapter's `judge` and logs one `kind="semantic"` entry; verify with a test using the Anthropic stub.
- [ ] 6.2 Raise `NotImplementedError` for `validator` and `hybrid` modes with a message naming the requested mode and the deferred `implement-runtime-type-check-modes` change; verify with a parametrized test.

## 7. Parallel dispatch

- [ ] 7.1 Implement `nous.runtime.parallel_for(call_id, iterable, body)` over `concurrent.futures.ThreadPoolExecutor` with a bounded worker count read from config; tag each task with its iteration index; verify with a test dispatching four tasks whose sleeps invert their completion order and asserting the returned list is in iteration order.
- [ ] 7.2 Thread an `ancestry` context var through the body so nested log entries carry `(parent_call_id, iteration_index)`; verify with a test asserting ancestry on each nested entry.

## 8. Exhaustive match and unwrap check

- [ ] 8.1 Implement `nous.runtime.exhaustive_match(call_id, subject, branches)` that dispatches by the subject's tag, records a `kind="semantic"` entry with the chosen tag as its verdict, and raises `Refusal` on an unmatched tag; verify with two tests.
- [ ] 8.2 Implement `nous.runtime.require_unwrap(answer, unwrap_call_id)` returning `answer.value` on a valid `Answer` and raising `TypeError` naming the call site otherwise; verify with two tests.

## 9. Call-id sidecar loader

- [ ] 9.1 Implement `nous.runtime.load_call_ids(module_file)` that reads `<module>.callids.json` beside the given module file path and returns the parsed mapping; verify with a fixture sidecar.
- [ ] 9.2 Raise `FileNotFoundError` naming the expected sidecar path when no sidecar is found; verify with a test.

## 10. Decorators

- [ ] 10.1 Implement `@nous.runtime.budget(tokens=..., cost=..., time=...)` attaching declared values to the function's runtime metadata (e.g. `__nous_budget__`); accumulate token and cost consumption from adapter results across the decorated function's dynamic extent and raise `BudgetExceeded` on exhaustion naming the function and ceiling; verify with a test that consumes past the token ceiling.
- [ ] 10.2 Implement `@nous.runtime.requires(**policy)` attaching the declared policy to the function's runtime metadata; verify by reading the metadata without invoking the function.

## 11. Narrowing checks (v1 scope guards)

- [ ] 11.1 Add a test asserting no entry in a completed run log carries `kind="side_channel"`; verify by running a program that calls `time.time()` outside a semantic call and confirming the log remains semantic-only.
- [ ] 11.2 Add a test confirming the v1 runtime does not monkey-patch `time`, `random`, `secrets`, `uuid`, `os.urandom`, or any socket/file read hook on import.

## 12. Validation handoff

- [ ] 12.1 Run `openspec validate implement-runtime-core --strict` and confirm it reports success; record the output.
- [ ] 12.2 Run `openspec show implement-runtime-core` and confirm it lists proposal, design, the `runtime` spec delta, and this tasks file.
- [ ] 12.3 Record the successor change names this proposal defers to — `implement-python-compat-hooks` (side-channel recording), `implement-runtime-compaction` (segmentation and compaction), `implement-runtime-type-check-modes` (validator and hybrid) — as bullets below so the next change-author inherits the backlog.

## 13. Deferred successors

- [ ] 13.1 `implement-python-compat-hooks`: install side-channel hooks for `time`, `random`, `secrets`, `uuid`, `os.urandom`, env reads, file reads, network reads; write `kind="side_channel"` log entries.
- [ ] 13.2 `implement-runtime-compaction`: segment run logs, compact across `satisfies` checkpoints, land the `nous compact` surface.
- [ ] 13.3 `implement-runtime-type-check-modes`: implement validator-mode and hybrid-mode semantic checks and memoization per bootstrap's `type-system` capability.
