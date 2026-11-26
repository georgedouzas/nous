# Tasks

## 1. Scaffolding

- [ ] 1.1 Create the `nous` Python package skeleton: `nous/__init__.py`, `nous/runtime/__init__.py`, `nous/runtime/hooks.py`, with a `pyproject.toml` declaring Python 3.11+ and no runtime dependencies beyond the stdlib. Verify by running `python -c "import nous.runtime"` in an editable install and confirming the import completes without error.
- [ ] 1.2 Add a `tests/` tree with `tests/runtime/hooks/` and the `pytest` dev dependency. Verify by running `pytest tests/runtime/hooks -q` and confirming an empty collection (no tests yet) exits zero.
- [ ] 1.3 Record the v1 attribute list as a module-level constant `V1_SURFACE` in `nous/runtime/hooks.py` whose entries are `(module, attr)` tuples. Verify by importing and asserting `set(V1_SURFACE)` equals the enumerated list in the spec's *v1 side-channel coverage patches an enumerated Python stdlib surface* requirement.

## 2. Run-log entry interface (consumed, not implemented here)

- [ ] 2.1 Agree with the `runtime` capability's implementation change on the `side_channel` entry constructor signature — `call_id: str`, `signature: str`, `value: Any`, `t_start: float`, `ancestry: Optional[str]`, `kind: Literal["side_channel"]` — and codify it as a Protocol `SideChannelEntry` in `nous/runtime/_log.py`. Verify by `mypy` passing against a stub `RunLog` that accepts this Protocol.
- [ ] 2.2 Codify the `ReplayDivergence` exception's structured fields — `current_call_id`, `current_signature`, `recorded_call_id`, `recorded_signature` — in `nous/runtime/exceptions.py`. Verify by instantiating it in a test and asserting each attribute round-trips.
- [ ] 2.3 Codify a replay-mode flag `RunLog.mode: Literal["record", "replay"]` on the shared run-log handle. Verify by a unit test that toggles the flag and confirms a module-level `is_replay()` helper reports the correct value.

## 3. Stack-walker call-id

- [ ] 3.1 Implement a `_call_id_at(frame) -> str` helper in `nous/runtime/hooks.py` that derives a deterministic id from the caller frame's `co_filename`, `co_firstlineno`, `co_name`, and the current enclosing semantic `call_id` (looked up from a thread-local). Verify by a test that calls the helper twice from the same source line in the same semantic scope and asserts byte-equal ids.
- [ ] 3.2 Implement a `_ancestry() -> Optional[str]` helper that reads the current enclosing semantic `call_id` from the runtime's semantic-call thread-local. Verify by a test that stacks two semantic calls deep, reads the ancestry, and asserts it names the inner call.
- [ ] 3.3 Implement the failure mode when frame fields are synthetic or missing — raise a structured `HookError` rather than synthesize an unstable id. Verify with a test that passes a synthesized `CodeType` and asserts the raise.

## 4. Attribute-replacement wrappers

- [ ] 4.1 Implement a wrapper factory `_make_wrapper(module_name, attr_name, original) -> Callable` that, on each call, writes a `side_channel` entry in record mode and does a log lookup in replay mode (per sections 5 and 6 below). Verify by a unit test that patches a single sentinel attribute and asserts both paths behave per the requirements.
- [ ] 4.2 Apply `_make_wrapper` to each scalar-return attribute: `time.time`, `time.monotonic`, `time.perf_counter`, `random.random`, `random.randint`, `random.choice`, `random.uniform`, `random.sample`, `uuid.uuid4`, `os.urandom`. Verify by one pytest per attribute asserting first-call recording and second-call-under-replay return of the logged value.
- [ ] 4.3 Handle `random.seed` as a record-only wrapper (seed is recorded in a side-channel entry; replay does not reconstitute a seeded generator). Verify with a test asserting the log entry carries `signature="random.seed"` and the seed arg and that subsequent `random.random()` under replay returns its own logged value, not a seed-derived one.
- [ ] 4.4 Handle `os.environ.__getitem__` via method-level replacement on the `os.environ` instance and, as a defense in depth, subscribe to the `sys.audit` `os.getenv` event per design.md H3. Verify by a test that reads `os.environ["PATH"]` and asserts a single `side_channel` entry is written.

## 5. First-run recording path

- [ ] 5.1 Implement the record-mode branch inside `_make_wrapper`: capture `t_start`, call the original attribute, build a `SideChannelEntry` with the captured `call_id`, signature, value, `t_start`, and ancestry, append to the run log, and return the value. Verify by a pytest that asserts exactly one entry is appended per call and that the returned value is the original's return value.
- [ ] 5.2 Handle non-serializable return values (e.g., `uuid.UUID`) by serializing via a dispatch table `_serialize(value) -> Any`. Verify by a test that a recorded `uuid.uuid4()` round-trips through the serializer and that replay reconstructs an equal `UUID`.

## 6. Replay path and divergence

- [ ] 6.1 Implement the replay-mode branch inside `_make_wrapper`: look up the log entry at the current `call_id`, assert `signature` equality, deserialize the value, return it. The original attribute MUST NOT be invoked. Verify by a test that patches `time.time` to a sentinel that raises if called and asserts the sentinel is never hit under replay.
- [ ] 6.2 Implement the `ReplayDivergence` raise for the "missing entry" case and the "signature mismatch" case. Verify by two pytests, one per case, asserting the exception type and its structured fields per the spec.
- [ ] 6.3 Verify the `os.urandom` replay path does not touch system entropy — by a test that patches the OS entropy source to raise and confirms the replayed value is returned.

## 7. Installer entrypoint and idempotency

- [ ] 7.1 Implement `nous.runtime.hooks.install() -> None` that iterates `V1_SURFACE`, runs the pre-patch reject check (section 8), swaps in wrappers, and records a module-level `_INSTALLED = True` flag. Verify by a pytest asserting `_INSTALLED` is `True` after a first call.
- [ ] 7.2 Guard `install()` with an idempotency check: on second invocation, return immediately. Verify by a test that calls `install()` twice and asserts no attribute is re-wrapped (by checking wrapper identity across calls).
- [ ] 7.3 Trigger `install()` from `nous/runtime/__init__.py` so `import nous.runtime` installs the hooks transitively. Verify by a test that imports `nous.runtime` into a fresh subprocess and asserts `time.time` is a wrapper, not the stdlib default.

## 8. Pre-patch reject check

- [ ] 8.1 Implement a `_check_pristine(V1_SURFACE) -> None` helper that, for each `(module, attr)`, resolves the attribute and compares it (via `is`) to its `importlib.import_module(module).__dict__[attr]` as captured by a fresh re-import under a scratch `importlib` loader. Verify by a test that returns without raising when the stdlib is untouched.
- [ ] 8.2 Implement the raise: if any attribute fails the pristine check, raise `HookInstallError(f"pre-patched attribute: {module}.{attr}")`. Verify by a test that pre-patches `random.random` and asserts the error message contains `random.random` and that `nous.runtime` fails to import.
- [ ] 8.3 Verify the import failure is observable in `sys.modules` — a test that catches the error and asserts `"nous.runtime"` is not in `sys.modules`.

## 9. Out-of-scope surfaces stay unhooked

- [ ] 9.1 Add negative tests asserting that after `import nous.runtime`, each of `open`, `pathlib.Path.read_text`, `pathlib.Path.read_bytes`, `socket.socket`, `urllib.request.urlopen`, `http.client.HTTPConnection`, `subprocess.run` is identical (via `is`) to its stdlib default.
- [ ] 9.2 Add a test asserting that calling `open("test.txt", "w")` during recording mode writes no run-log entry.
- [ ] 9.3 Add a test asserting `import requests` followed by `import nous.runtime` does not install any wrapper on any `requests.*` attribute.

## 10. Conformance and handoff

- [ ] 10.1 Run `openspec validate implement-python-compat-hooks --strict` and confirm the change validates with no warnings.
- [ ] 10.2 Run the full `pytest tests/runtime/hooks -q` and confirm every requirement in `specs/python-compat/spec.md` is covered by at least one green test; verify by a short mapping table in the PR description listing requirement heading → test file::test name.
- [ ] 10.3 Record the next successor change's working title — covering filesystem reads (`open`, `pathlib.Path.read_*`) along the same contract — under section 11.

## 11. Successor implementation change

- [ ] 11.1 Capture the title of the follow-up change that extends `nous.runtime.hooks` to cover filesystem reads, and verify by writing one bullet below naming that change.

## Workflow follow-up

- Archive this change via `openspec archive implement-python-compat-hooks` once the review requirements are satisfied, which folds the ADDED python-compat requirements into the main `openspec/specs/python-compat/spec.md`.
- After archive, kick off the filesystem-reads successor change recorded in section 11.
