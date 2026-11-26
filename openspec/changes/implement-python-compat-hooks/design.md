# Design

## Context

This change lands the first runnable piece of Nous's `python-compat` capability: the side-channel recording hooks over the Python stdlib. It operationalizes two bootstrap decisions:

- **Bootstrap [design.md](/Volumes/T7/Projects/Personal/nous/openspec/changes/bootstrap-nous-language/design.md) D1 — *Determinism is enforced by a replay-first execution model*.** The run log is the source of truth; hooked calls on first run write log entries, and in replay mode they return logged values without invoking the Python source. This module is one of the two call paths — semantic calls being the other — that write run-log entries, and the only one that covers nondeterminism originating inside stdlib C code.
- **Bootstrap design.md D7 — *Nondeterministic Python APIs are recorded, not banned*.** v1 does not forbid `time.time()` or `random.random()`; it wraps them. The compiler's reject-list stays small (only patterns the runtime cannot record around); everything else goes through a recording hook. v1 picks an initial, enumerated subset of "everything else" and defers the rest to successor changes along the same contract.

The parent [python-compat spec](/Volumes/T7/Projects/Personal/nous/openspec/changes/bootstrap-nous-language/specs/python-compat/spec.md) already declares, in general terms, that hooks SHALL cover a stdlib surface including `time`, `random`, `secrets`, `uuid`, `os.urandom`, env reads, filesystem, and network. v1 narrows that to a bounded set that is tractable to specify and test exhaustively; it does not expand the declared surface.

## Goals / Non-Goals

**Goals:**

- Specify a single Python module, `nous.runtime.hooks`, whose observable behavior fully determines v1 compliance.
- Pin the v1 surface list by attribute, not by "concept," so a successor change that adds `open` or `socket.socket.recv` extends the list rather than re-interpreting it.
- Define the install contract (transitive via `import nous.runtime`, idempotent, pre-patch-rejecting) precisely enough that two independent implementations behave identically for the same test.
- Define the replay-mismatch failure surface (`ReplayDivergence` carrying the `call_id` and signature) so that audit tooling can diagnose divergence without reading the hooks source.

**Non-Goals:**

- No implementation of the run-log entry format itself — that is the `runtime` capability's responsibility; this change takes the entry shape as an interface.
- No implementation of filesystem, network, or subprocess recording.
- No `from python import X with wrapping(...)` compiler support — that requires a compiler change first.
- No `nous.run` entrypoint for Python callers, and no nested-`nous.run` ancestry threading.
- No performance targets. Hook overhead on first run is dominated by log I/O; replay overhead is dominated by log lookup.
- No commitment to a specific log store or lookup index.

## Decisions

### H1. Hook installation is a transitive side-effect of `import nous.runtime`, not an explicit call

A Nous-emitted module imports `nous.runtime` for other reasons (run-log handle, semantic exceptions, replay-mode flag). Making hook installation a transitive side-effect of that import means **no Nous-emitted module can skip installation**, which is the property D1 depends on for replayable determinism. An explicit `nous.runtime.hooks.install()` call would be skippable by human-authored `.py` files that embed Nous later, defeating D7's "record, not ban" posture for those embedders.

Installation is **idempotent**: a re-import, or an explicit second call to the installer, is a no-op. Idempotency is required because `nous.runtime` can be imported from multiple sibling modules in a compiled artifact.

**Alternatives considered:** Explicit `install()` call (skippable, breaks D1 under embedder paths). An import hook on `sys.meta_path` that rewrites `import time` call sites (invasive, breaks modules that already imported `time` before `nous.runtime`, and offers no advantage over attribute replacement). Deferred lazy install on first use (introduces a visible non-determinism window before the first hook runs).

### H2. The v1 surface is an enumerated attribute list, not a predicate

v1 patches **exactly** the following attributes, chosen because each returns a single scalar value with no mutable interior state, which keeps the serialization story trivial and defers the harder interior-state surfaces to successor changes:

- `time.time`, `time.monotonic`, `time.perf_counter`
- `random.random`, `random.randint`, `random.choice`, `random.uniform`, `random.sample`, and the module-level `random.seed` (seed is recorded, not reproduced from the log)
- `uuid.uuid4`
- `os.urandom`
- `os.environ.__getitem__`

Pinning the list by attribute means a successor change that adds `pathlib.Path.read_text` **extends** this list in its own delta; there is no implicit coverage surface. This is the same stance bootstrap's compiler reject-list takes — the rule is enumerable, the enforcement is mechanical.

**Alternatives considered:** Hook every module in a predicate ("any function in `time`, `random`, `uuid`"). Rejected: predicates drift as stdlib adds attributes (e.g., `random.binomialvariate` in 3.12), and a drifted predicate quietly expands the recorded surface without a spec change.

### H3. `sys.audit` events are used only for surfaces that resist attribute replacement; attribute replacement is the default

Most v1 surfaces (`time.time`, `random.random`, `uuid.uuid4`, `os.urandom`) are plain module-level attributes that attribute replacement — assigning `time.time = _wrapped_time` — handles cleanly. For surfaces where attribute replacement is fragile (`os.environ.__getitem__` on the module-level `os.environ` instance, or `random.seed` which must stay callable on the module as well as the `Random` class), the installer **may** additionally subscribe to the matching `sys.audit` event (e.g. `os.getenv`) to catch paths that bypass the replaced attribute. v1 requires the behavior; the technique is an implementation detail.

Keeping technique in `design.md` and behavior in `spec.md` means the spec does not break if the Python stdlib changes its internal plumbing — for example, if `os.environ.__getitem__` is refactored to a C-level descriptor that resists attribute replacement, the implementation can switch to `sys.audit('os.getenv')` wholesale without any spec delta.

**Alternatives considered:** `sys.audit` everywhere (slower on the hot path and gives no `call_id` ancestry without an extra walk). Attribute replacement everywhere (fragile for `os.environ.__getitem__`). Rewriting `import` statements at compile time (requires compiler change, out of scope for this v1).

### H4. Pre-patched attributes fail the import, naming the attribute

If a user `.py` module sets `random.random = lambda: 0.5` and **then** writes `import nous.runtime`, the installer refuses with an error naming the attribute. The ergonomics question — "which friendly message, with which fix hint" — is a detail; the contract point is that the import must fail rather than silently layer a hook over a monkey-patch (which would record the monkey-patch's output as if it were the real Python's, poisoning replay).

This operationalizes, at the runtime layer, bootstrap's compiler reject-list rule *"assignment to `sys.modules` or any `nous.runtime` recording hook"*: the compiler catches source-level monkey-patching; this hook catches runtime-level monkey-patching that occurred before `nous.runtime` was imported (e.g., in a user-supplied conftest.py).

**Alternatives considered:** Overwrite silently (poisons replay). Warn but continue (same, with a log line nobody reads). Abort only for a subset (arbitrary; the attribute list is already enumerated, so "all of it or none" is the honest contract).

### H5. `call_id` is assigned by the runtime's stack-walker at hook entry, not by the compiler

Unlike semantic-call `call_id`s, which the compiler assigns at build time per the `compiler` capability (bootstrap's runtime spec requires this: *Call ids are stable across runs and assigned at build time*), Python stdlib calls originate inside opaque C and Python code the Nous compiler never sees. The hook therefore walks the Python frame stack **at the moment of entry** and derives a `call_id` from the deterministic source location plus the enclosing semantic `call_id` (its ancestor in the run log). This keeps the entry traceable to a source line without requiring the compiler to pre-annotate every possible stdlib call site (which is impossible for library code).

This is a specific implementation of bootstrap's runtime requirement *Every recorded side-channel call writes a run-log entry* with a `call_id`, specialized for calls whose site is outside compiler control. Semantic calls remain compiler-assigned; side-channel calls are stack-walker-assigned; the two live in the same run log under distinct `kind` tags.

**Alternatives considered:** Monotonic counter (no cross-run stability; replay fails on any divergent interleaving). Hash of the arguments (collides across loop iterations). Pass a `call_id` through from the semantic caller (impossible for library code deep in a call chain the compiler did not see).

### H6. Replay divergence raises, carrying the `call_id` and signature

Bootstrap's runtime spec already defines `ReplayDivergence` as a first-class exception. v1's contract point is specifically that **two kinds of divergence** surface through it: the `call_id` does not match a log entry at all (new call site compared to the recorded run), or the signature at the recorded `call_id` differs (the same source location now calls a different attribute — e.g. the hook finds `random.randint` where the log recorded `random.uniform`). Both failure modes carry the same exception type but distinct payload fields, so audit tooling can branch on cause without parsing a message string.

**Alternatives considered:** A single opaque `ReplayDivergence` with just a message (forces tools to regex parse). Two sibling exception types (duplicates the catch-by-name surface for no gain; bootstrap's exception taxonomy is deliberately small).

### H7. Out-of-scope surfaces are not patched by v1, and v1 says nothing about their behavior

A Nous program that reads a file with `open()` under this v1 will see undefined replay behavior — the hook module does not install over `open`, and the parent `python-compat` spec says such reads *should* be recorded, but v1 does not deliver that. A successor change extends `nous.runtime.hooks` to cover `open`, `pathlib`, `socket`, etc., along the same contract. v1 does **not** forbid these calls (that would be the "ban" posture D7 rejects); it leaves them unhooked. Programs that depend on replayable file reads must wait for the successor change.

**Alternatives considered:** Install a "best effort" hook on `open` in v1 and leave gaps (ships broken determinism; worse than the honest gap). Fail at import if a Nous module statically imports `socket` (bans a legitimate Python module from a Python-superset; violates D7).

## Risks / Trade-offs

- **Risk:** The stack-walker in H5 derives `call_id` from the deterministic source location, but Python frames can be synthesized (e.g., via `types.CodeType`) or stripped (compiled wheels without source). → Mitigation: the `call_id` derivation is defined in terms of frame-available fields (`co_filename`, `co_firstlineno`, `co_name`) plus the ancestor `call_id`; when any of these is missing, the hook raises rather than synthesize an unstable id. The successor `nous.run` change will surface a cleaner error path.
- **Risk:** `random.seed` records but does not reproduce — in replay, seeding is logged as a side-effect but downstream `random.random()` calls get their values from the log, not from a re-seeded generator. This is correct but surprising to a reader who expects seed-equivalence. → Mitigation: the spec requirement for `random.seed` is explicit that the seed is recorded, not reconstituted; replay is log-driven per D1.
- **Risk:** `os.environ.__getitem__` is read-heavy in real programs (every library call may read `PATH`, `HOME`, etc.) and verbose logs will dominate side-channel volume. → Mitigation: bootstrap's runtime capability already provides log segmentation and compaction; env reads are a natural candidate for collapsing to a per-run dictionary snapshot in a later compaction change. v1 records them individually.
- **Trade-off:** v1 covers no I/O surface. A program whose nondeterminism lives entirely in `open()` sees no replay benefit after this change lands. This is intentional: shipping a narrow, honest v1 is strictly better than shipping a wide, incomplete one that silently drops unhooked reads.
- **Trade-off:** H3 permits two implementation techniques (attribute replacement and `sys.audit`) for the same surface. A conformance test must therefore exercise the observable behavior, not the technique. The spec is written that way.

## Open Questions

- Should the pre-patch reject check (H4) also catch patches that happen **after** `import nous.runtime` but before the first hooked call? v1 catches only import-time patches; a successor change may install a `sys.setprofile`-style watcher. The v1 contract is sufficient for the common CPython path.
- How is the hook module's version pinned into the run log so a divergence caused by v2 adding a hook can be diagnosed? Likely a `hooks_version` field in the log header; defer to the runtime capability's artifact-format change.
- Does `secrets.token_bytes` belong in v1 or v2? v1 excludes it to keep the surface list small; the parent `python-compat` spec declares `secrets` in its stdlib list, so a successor change picks it up at low cost.
