# Spec Delta

## Purpose

Defines how Nous and Python coexist — Python as both host language and compile target, the one declared seam for opaque Python modules (`from python import ... with wrapping(...)`), the side-channel recording hooks installed over Python's stdlib, and the compiled `.py` + `.pyi` output format consumable by Python tooling.

## ADDED Requirements

### Requirement: Nous compiles to plain Python plus runtime hooks

The Nous compiler SHALL emit, for every `.nous` source file, a plain Python module that imports from the `nous` runtime library and runs under any conforming Python 3.11+ interpreter. The emitted Python MUST be human-readable and debuggable with ordinary Python tools (`pdb`, `pyright`, `ruff`, `pytest`). No non-standard Python syntax SHALL appear in the emitted output.

#### Scenario: Compiled output is plain Python

- **WHEN** `nous build` compiles `foo.nous`
- **THEN** the emitted `foo.py` parses under CPython 3.11+ without syntax errors
- **AND** stepping through it in `pdb` yields source lines that trace back to `foo.nous`

### Requirement: The compiler emits `.pyi` stubs for the Python type-checker

For every emitted `.py`, the compiler SHALL also emit a `.pyi` stub that captures the types of Nous constructs — `agent` classes, `semantic type` declarations, `Answer[T]` envelopes, declared Python-import wrappings — in a form that pyright and pylance can consume without executing the module.

#### Scenario: Stubs allow type-checking without running the compiler's runtime

- **WHEN** pyright is run against the emitted `.pyi` set
- **THEN** every Nous-added type is reported with its correct signature
- **AND** no import of `nous.runtime` triggers execution

### Requirement: Python imports pass through unchanged by default

Any `import x` or `from x import y` in a Nous source where `x` is a plain Python module SHALL pass through to the emitted Python unchanged. No wrapping declaration is required for Python modules whose nondeterminism the runtime can record automatically (per the runtime capability's side-channel coverage).

#### Scenario: Plain Python import compiles unchanged

- **WHEN** a Nous source writes `from sklearn.cluster import KMeans`
- **THEN** the emitted Python contains the identical import
- **AND** no `with wrapping(...)` is required

### Requirement: Opaque Python modules require a declared wrapping

A Python module the runtime cannot instrument — a C extension with its own global state, a `ctypes` binding, a module declared opaque in the `python-compat` opaque registry — SHALL require `from python import x with wrapping(...)`. The compiler MUST reject an unwrapped import of such a module at build time.

#### Scenario: Opaque module without wrapping is rejected

- **WHEN** a Nous source imports an opaque Python module without `with wrapping(...)`
- **THEN** `nous build` exits non-zero
- **AND** names the module and the required wrapping form

#### Scenario: Wrapped opaque import is accepted

- **WHEN** a Nous source imports an opaque module with `with wrapping(kind=Answer[T], provenance=erased, confidence=1.0)`
- **THEN** compilation succeeds
- **AND** the emitted Python routes every call through the declared wrapping

### Requirement: Declared wrappings specify kind, provenance, confidence, cost, and permissions

Every `with wrapping(...)` SHALL declare at least: the result `kind` (e.g., `Answer[str]`), the `provenance` policy (`erased` or `preserve-from=<argument-name>`), the `confidence` value or source, the declared `cost` (tokens, model-cost, wall-clock-ms), and the required `permissions`. A wrapping missing any of these MUST be rejected at build time.

#### Scenario: Complete wrapping is accepted

- **WHEN** `with wrapping(kind=Answer[str], provenance=erased, confidence=1.0, cost={tokens:0, wall_clock_ms:500}, permissions=["net:crm.internal"])` is declared
- **THEN** the compiler accepts the import and threads the declaration into the compiled artifact

#### Scenario: Missing field is rejected

- **WHEN** a wrapping omits one of the required fields
- **THEN** `nous build` exits non-zero
- **AND** names the missing field

### Requirement: Side-channel recording hooks cover the declared Python stdlib surface

The `nous` runtime SHALL install recording hooks over a declared set of Python stdlib surfaces — at minimum `time.time`, `time.monotonic`, `random`, `secrets`, `uuid`, `os.urandom`, `os.environ` reads, filesystem reads (`open`, `pathlib.Path.read_*`), and network reads (`socket`, `urllib`, `http.client`, `requests` if installed). A call to any hooked surface MUST produce a side-channel run-log entry per the runtime capability.

#### Scenario: `time.time()` is recorded on first run

- **WHEN** a Nous program calls `time.time()`
- **THEN** the returned value is written to the run log with `kind=side_channel`
- **AND** replay returns the recorded value without calling the clock

### Requirement: Compiler reject-list covers only uncontainable Python patterns

The compiler's reject-list SHALL contain only patterns the runtime cannot record around. No other Python construct MAY be added to the reject-list without a capability change.

#### Scenario: Reject-list members are enumerated

- **WHEN** a source contains any of `exec`, `eval`, dynamic `compile`, dynamic `__import__` with a non-literal name, `threading.Thread`, `concurrent.futures.ThreadPoolExecutor`, `multiprocessing`, assignment to `sys.modules` or any `nous.runtime` recording hook, direct `ctypes` use without declared wrapping, or `subprocess.*` not routed through a declared tool
- **THEN** `nous build` exits non-zero
- **AND** names the offending call site and the rule id

#### Scenario: Ordinary Python construct passes through

- **WHEN** a Nous source uses metaclasses, descriptors, context managers, decorators, generators, async/await, or any construct not on the reject-list
- **THEN** the compiler accepts it
- **AND** the emitted Python preserves the construct

### Requirement: Python callers embed Nous via a `nous.run` entrypoint

A Python caller SHALL embed a compiled Nous artifact by calling `nous.run(artifact_path, inputs, run_log=None) -> RunResult`. The returned `RunResult` MUST expose the program's return value as an `Answer[T]`-shaped named tuple and the resulting run log. The caller MUST NOT instantiate an `agent` class directly outside a Nous source file.

#### Scenario: nous.run returns a RunResult with named-tuple answer

- **WHEN** Python calls `nous.run("dist/app.nxc", inputs)`
- **THEN** the result exposes a named tuple with `value`, `provenance`, `confidence`
- **AND** exposes the run log

#### Scenario: Direct agent instantiation from a non-Nous `.py` file is refused

- **WHEN** Python code outside a `.nous` source attempts to construct an `agent` class
- **THEN** the construction is refused at runtime
- **AND** the error names `nous.run` as the required entrypoint

### Requirement: Nested nous.run participates in the caller's run log

If a Python frame reached through `nous.run` calls `nous.run` again on a sub-artifact, the sub-artifact's semantic and side-channel calls SHALL be recorded under a nested-call ancestry in the caller's run log. Replay MUST reproduce the ancestry so nested verdicts resolve from the same log.

#### Scenario: Nested nous.run writes under the caller's ancestry

- **WHEN** a Nous program invokes `nous.run` on a sub-artifact
- **THEN** the sub-artifact's log entries record an ancestry naming the enclosing call id
- **AND** replay resolves nested verdicts from the same log
