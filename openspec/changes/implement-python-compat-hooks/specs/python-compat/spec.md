# Spec Delta

## Purpose

Narrows the bootstrap `python-compat` capability's open-ended *Side-channel recording hooks cover the declared Python stdlib surface* requirement to a concrete v1 implementation: a Python module `nous.runtime.hooks` that installs transitively from `import nous.runtime`, covers an enumerated v1 attribute list over `time`, `random`, `uuid`, and `os`, writes a `side_channel` run-log entry on first run, returns the recorded value in replay mode, raises `ReplayDivergence` on mismatch, and refuses to install over pre-existing monkey-patches of the hooked attributes. v1 does not patch filesystem, network, or subprocess surfaces; those are explicitly deferred to successor changes along the same contract. The bootstrap requirements for the `python-compat` capability remain unchanged and are not modified by this delta.

## ADDED Requirements

### Requirement: `nous.runtime.hooks` installs v1 side-channel recording at import time

Importing `nous.runtime` SHALL transitively import `nous.runtime.hooks` and, as a side-effect of that import, install recording wrappers over every attribute in the v1 side-channel surface. Installation MUST be idempotent: a re-import of `nous.runtime`, or a second call to the installer in the same interpreter, MUST NOT double-wrap any attribute and MUST succeed. This operationalizes bootstrap design.md D1 for the v1 surface.

#### Scenario: Importing nous.runtime installs the v1 hooks

- **WHEN** a Python interpreter executes `import nous.runtime` for the first time
- **THEN** every attribute in the v1 surface resolves to a recording wrapper rather than its stdlib default
- **AND** `nous.runtime.hooks` is present in `sys.modules`

#### Scenario: Re-importing nous.runtime is a no-op

- **WHEN** `import nous.runtime` executes a second time in the same interpreter
- **THEN** no attribute is re-wrapped
- **AND** each hooked attribute remains the wrapper installed by the first import

#### Scenario: Installation never fails on repeat

- **WHEN** `nous.runtime.hooks.install()` is invoked explicitly after the transitive import
- **THEN** the call returns without error
- **AND** no attribute is re-wrapped

### Requirement: v1 side-channel coverage patches an enumerated Python stdlib surface

v1 SHALL install recording hooks over exactly the attributes enumerated below. Attributes outside this list — including filesystem (`open`, `pathlib.Path.read_text`, `pathlib.Path.read_bytes`), network (`socket`, `urllib`, `http.client`, `requests`), and subprocess surfaces — MUST NOT be patched by v1. This narrows bootstrap's *Side-channel recording hooks cover the declared Python stdlib surface* to the v1 slice; a successor change extends the enumerated list.

#### Scenario: The v1 enumerated attribute list is exhaustive

- **WHEN** `nous.runtime.hooks.install()` finishes
- **THEN** the attributes `time.time`, `time.monotonic`, `time.perf_counter`, `random.random`, `random.randint`, `random.choice`, `random.uniform`, `random.sample`, `random.seed`, `uuid.uuid4`, `os.urandom`, and `os.environ.__getitem__` are each replaced by a recording wrapper
- **AND** no other stdlib attribute is modified

#### Scenario: Filesystem and network surfaces are not patched in v1

- **WHEN** `nous.runtime.hooks.install()` finishes
- **THEN** `open`, `pathlib.Path.read_text`, `pathlib.Path.read_bytes`, `socket.socket`, `urllib.request.urlopen`, `http.client.HTTPConnection`, and `subprocess.run` resolve to their stdlib defaults
- **AND** no recording wrapper has been installed over any of them

### Requirement: Hooked calls write a side-channel run-log entry on first run

In recording mode, every call to a v1 hooked attribute SHALL write exactly one run-log entry with `kind=side_channel` per the `runtime` capability. The entry MUST carry a `call_id` assigned by the runtime's stack-walker at hook entry, a `signature` of the form `<module>.<function>`, the serialized return value, the `t_start` timestamp, and an `ancestry` naming the enclosing semantic `call_id` when one is in scope.

#### Scenario: time.time() writes one side-channel entry with the v1 fields

- **WHEN** a Nous program in recording mode calls `time.time()`
- **THEN** the runtime writes exactly one run-log entry with `kind=side_channel`
- **AND** the entry carries `call_id`, `signature="time.time"`, the returned float as `value`, `t_start`, and `ancestry`

#### Scenario: Call under an enclosing semantic call carries that ancestry

- **WHEN** a hooked call executes inside a semantic `judge` whose `call_id` is `sem_42`
- **THEN** the side-channel entry's `ancestry` field names `sem_42`

#### Scenario: Call outside any semantic scope has an empty ancestry

- **WHEN** a hooked call executes at module top level with no enclosing semantic call
- **THEN** the entry's `ancestry` field is empty or omitted

#### Scenario: random.seed records the seed argument rather than its effect

- **WHEN** a Nous program in recording mode calls `random.seed(42)`
- **THEN** the run-log entry carries `signature="random.seed"` and `value=42` (or its serialized form)
- **AND** no downstream `random.random()` call reproduces values from this seed under replay; replay reads each value from its own log entry

### Requirement: Hooked calls return the logged value in replay mode

When the runtime is in replay mode and the current `call_id` and signature match a side-channel log entry, the hooked wrapper SHALL return the entry's recorded value verbatim without invoking the underlying Python function. The clock, random generator, UUID source, system entropy source, and environment dictionary MUST NOT be touched for a matched replay call. This operationalizes bootstrap design.md D1 — the run log is the source of truth — for every v1 hooked attribute.

#### Scenario: Matched replay returns the logged value

- **WHEN** replay is active and a `time.time()` call matches a log entry at its `call_id` with `signature="time.time"`
- **THEN** the wrapper returns the entry's recorded float
- **AND** the system clock is not read

#### Scenario: Matched replay does not read os.urandom

- **WHEN** replay is active and an `os.urandom(16)` call matches a log entry at its `call_id` with `signature="os.urandom"`
- **THEN** the wrapper returns the entry's recorded bytes
- **AND** `/dev/urandom` (or its platform equivalent) is not read

#### Scenario: Matched replay does not call the RNG

- **WHEN** replay is active and a `random.random()` call matches a log entry at its `call_id`
- **THEN** the wrapper returns the entry's recorded float
- **AND** `random._inst.random` is not invoked

### Requirement: Hooked calls raise ReplayDivergence on call-id or signature mismatch

In replay mode, if a hooked call either finds no log entry at its stack-walker-assigned `call_id`, or finds an entry whose `signature` does not equal the current call's signature, the wrapper SHALL raise `ReplayDivergence` as defined in the `runtime` capability. The exception MUST carry the current and (when present) recorded `call_id` and `signature`. The underlying Python function MUST NOT be invoked on divergence.

#### Scenario: Missing log entry raises ReplayDivergence

- **WHEN** replay is active and a hooked call executes at a `call_id` for which the run log has no entry
- **THEN** the wrapper raises `ReplayDivergence`
- **AND** the exception's fields name the current `call_id` and signature

#### Scenario: Signature mismatch raises ReplayDivergence

- **WHEN** replay is active and the log entry at the current `call_id` has `signature="random.uniform"` but the current call's signature is `random.randint`
- **THEN** the wrapper raises `ReplayDivergence`
- **AND** the exception's fields name both `random.randint` (current) and `random.uniform` (recorded)

#### Scenario: Divergence does not consult the Python source

- **WHEN** the wrapper raises `ReplayDivergence` for either cause
- **THEN** the underlying attribute's stdlib implementation is not invoked

### Requirement: Pre-patched hook targets cause `import nous.runtime` to fail

Before patching, `nous.runtime.hooks` SHALL verify that every v1 attribute still resolves to its stdlib default. If any attribute has been re-bound by user code before `import nous.runtime` executes, the installer MUST raise an error naming the offending attribute and the `import nous.runtime` statement MUST fail. This operationalizes, at the runtime layer, bootstrap's reject-list rule against pre-install monkey-patching of recording hooks.

#### Scenario: A pre-patched random.random fails the import

- **WHEN** a user `.py` module sets `random.random = lambda: 0.5` and then executes `import nous.runtime`
- **THEN** the import raises an error naming `random.random`
- **AND** `nous.runtime` is not loaded into `sys.modules`

#### Scenario: An unmodified stdlib surface imports cleanly

- **WHEN** no v1 attribute has been re-bound before `import nous.runtime` executes
- **THEN** the import succeeds
- **AND** every v1 attribute is replaced by its recording wrapper

#### Scenario: The error names the attribute, not a generic failure

- **WHEN** `uuid.uuid4` has been pre-patched before `import nous.runtime`
- **THEN** the raised error's message includes the string `uuid.uuid4`

### Requirement: v1 does not patch surfaces outside the enumerated list

v1 SHALL NOT install any wrapper, audit subscriber, or import hook over any attribute outside the v1 enumerated list, and the hook module SHALL NOT fail or warn on the presence of unpatched surfaces. A Nous program that calls such a surface MUST see standard Python behavior with no run-log entry written. A successor change extends `nous.runtime.hooks` to cover filesystem, network, and subprocess surfaces along the same contract.

#### Scenario: open() runs unhooked in v1

- **WHEN** a Nous program in recording mode calls `open("foo.txt", "r")`
- **THEN** the call executes the stdlib `open` and returns a file object
- **AND** no run-log entry is written

#### Scenario: A socket connect runs unhooked in v1

- **WHEN** a Nous program calls `socket.socket().connect((host, port))`
- **THEN** the call executes stdlib `socket.socket` and `connect` unmodified
- **AND** no run-log entry is written

#### Scenario: Importing a network library does not fail at build or install time

- **WHEN** a Nous source contains `import requests` or `import urllib.request`
- **THEN** `nous build` accepts it (per bootstrap's *Python imports pass through unchanged by default*)
- **AND** `import nous.runtime` succeeds without installing any hook over those modules
