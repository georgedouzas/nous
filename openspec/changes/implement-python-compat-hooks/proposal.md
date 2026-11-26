# Proposal

## Why

The bootstrap change [bootstrap-nous-language](/Volumes/T7/Projects/Personal/nous/openspec/changes/bootstrap-nous-language/) fixes the design contract for Nous but produces no runnable artifact. Its `python-compat` capability declares — via the requirement *Side-channel recording hooks cover the declared Python stdlib surface* — that the runtime SHALL record every Python-stdlib nondeterministic observation, so that semantic programs can replay against a prior run log (bootstrap [design.md](/Volumes/T7/Projects/Personal/nous/openspec/changes/bootstrap-nous-language/design.md) D1: *determinism via replay-first execution*; D7: *nondeterministic Python APIs are recorded, not banned*). That requirement is specified but not implemented.

This change lands the **v1 reference implementation** of the side-channel recording surface as a concrete Python module, `nous.runtime.hooks`. It narrows bootstrap's open-ended surface list to a bounded, enumerated v1 set that is small enough to specify end-to-end, test exhaustively, and ship before the rest of the runtime. Filesystem, network, and subprocess recording — and the `from python import X with wrapping(...)` compiler syntax — are deferred to successor changes. v1 is the minimum surface needed to replay a Nous program whose only side-channels are the clock, random numbers, UUIDs, system entropy, and environment reads — the common case for every semantic-call-dominated Nous program.

## What Changes

- Define the `nous.runtime.hooks` module: the import-time installer that patches a declared v1 set of Python stdlib attributes (`time.time`, `time.monotonic`, `time.perf_counter`; `random.random`, `random.randint`, `random.choice`, `random.uniform`, `random.sample`, module-level seed; `uuid.uuid4`; `os.urandom`; `os.environ.__getitem__`) with recording wrappers.
- Define hook installation triggered transitively by `import nous.runtime`, idempotent across repeated imports in the same interpreter.
- Define the run-log entry each hooked call writes on first run: `kind=side_channel` per [runtime capability](/Volumes/T7/Projects/Personal/nous/openspec/changes/bootstrap-nous-language/specs/runtime/spec.md), plus a `call_id` assigned by the runtime's stack-walker at hook entry, the Python call signature as `module.function.name`, the serialized return value, the `t_start` timestamp, and the ancestry naming the enclosing semantic `call_id` when one exists.
- Define replay behavior for every hooked attribute: in replay mode the wrapper returns the logged value without invoking the Python source; a `call_id` or signature mismatch raises `ReplayDivergence`.
- Define the import-time **reject-list check**: if any of the v1 attributes has been monkey-patched before `import nous.runtime`, the import fails with an error naming the offending attribute. This operationalizes bootstrap's compiler reject-list rule *"assignment to `sys.modules` or any `nous.runtime` recording hook"* at the runtime layer.
- Explicitly scope out, for v1: filesystem reads (`open`, `pathlib.Path.read_text`, `pathlib.Path.read_bytes`); network reads (`socket`, `urllib`, `http.client`, `requests`); subprocess output; the `from python import X with wrapping(...)` compiler syntax; the `nous.run` embedding entrypoint; nested `nous.run` ancestry threading. Each is a follow-up change.

## Capabilities

### New Capabilities

<!-- None. v1 narrows and refines an existing capability. -->

### Modified Capabilities

- `python-compat`: v1 narrows bootstrap's open-ended *side-channel recording hooks cover the declared Python stdlib surface* requirement to a concrete module (`nous.runtime.hooks`), a concrete v1 surface list, concrete first-run and replay behaviors, and a concrete reject-list check against pre-existing monkey-patches.

## Impact

- **Affected code**: Introduces the `nous.runtime.hooks` Python module (new file in the as-yet-uncreated `nous` Python package) and a transitive import from `nous.runtime.__init__`. Adds a test corpus under `tests/runtime/hooks/` that exercises each hooked attribute for first-run recording, idempotent install, replay match, replay divergence, and the pre-patch rejection path.
- **APIs**: Fixes the externally observable semantics of the v1 side-channel surface. Downstream Nous programs that depend only on this surface for nondeterminism become replayable end-to-end after this change lands.
- **Dependencies**: Requires the `runtime` capability's run-log entry shape (`kind=side_channel`, `call_id`, `t_start`, ancestry) to be implemented; this proposal does not deliver that but takes it as an interface. Later implementation changes for `runtime` must land first or concurrently.
- **Downstream**: Unblocks v1 of a reference runtime that can replay a Nous program whose only side-channels are in the v1 set. Explicitly does not block changes for filesystem/network/subprocess recording — those extend the hook module along the same contract.
- **Users**: No surface-visible syntax change. A Nous program that today calls `time.time()` or `random.random()` will, after this change lands in a runtime implementation, get replayable determinism for those calls without any source edit.
