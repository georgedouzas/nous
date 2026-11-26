# Proposal

## Why

The bootstrap change ([`bootstrap-nous-language`](../bootstrap-nous-language/proposal.md)) fixes the eight capability contracts for Nous but produces no runnable artifact. The `compiler` capability — the elaborator from Nous surface syntax to plain Python plus `nous.runtime` calls — is the first capability that must ship code before any other implementation work can begin. Every later change (runtime, stdlib, tooling, python-compat side-channels) consumes the compiler's `.py` + `.pyi` + source-map + compiled-artifact output and depends on stable call-ids. A narrow v1 compiler unblocks the downstream pipeline without waiting for the full surface.

This change delivers that v1 — deliberately narrower than the bootstrap `compiler` spec so the first shipping compiler is reviewable, testable, and small. Unimplemented surface pieces (`semantic while`, `semantic for`, hybrid/validator-mode semantic types, declared Python-import wrapping) are deferred to named successor changes and MUST be rejected by the v1 compiler with a one-line "not yet implemented in v1" message rather than silently accepted.

The v1 compiler is a Rust binary extending Astral's `ruff_python_parser` crate per decision D8 of the bootstrap [`design.md`](../bootstrap-nous-language/design.md).

## What Changes

- Add v1-implementation requirements to the `compiler` capability that narrow (never contradict) the bootstrap-level behavioral requirements.
- Fix the v1 accepted surface: `agent` classes with parser-enforced system-prompt docstring; `semantic type` declarations in **judged mode only**; semantic `if` with an else branch; `parallel for`; exhaustive `match` on tagged semantic types; `Answer[T]` unwrap-check at every `.value` site.
- Fix the v1 elaboration target: plain Python 3.11, importing from `nous.runtime`.
- Fix the v1 call-id scheme: deterministic from `(module path, structural path)` pair, stable across non-semantic edits.
- Fix the v1 per-file output: `.py` sibling, `.pyi` stub, source-map JSON entry.
- Fix the v1 artifact output: a single compiled bundle carrying the call-id map.
- Fix the v1 reject-list: the five uncontainable Python patterns from bootstrap `python-compat` spec, applied as literal AST pattern matches.
- Fix the v1 CLI surface: `nous build` with `--emit=python-only` flag.
- Fix the v1 incremental cache: module-level, keyed by source content hash.
- Explicitly reject (as "deferred in v1") hybrid-mode and validator-mode semantic types, semantic `while`, semantic `for`, and `from python import X with wrapping(...)` import syntax — each surfaces a build error naming the successor change that will land it.

## Capabilities

### New Capabilities

<!-- None. This change ADDS requirements to the existing `compiler` capability declared in the bootstrap change. -->

### Modified Capabilities

- `compiler`: ADDS v1-implementation requirements narrowing the bootstrap-level behavioral contract — Rust+ruff_python_parser toolchain, judged-mode-only semantic types, semantic `if` and `parallel for` only (semantic `while`/`for` deferred), literal AST reject-list, `(module path, structural path)` call-id scheme, `--emit=python-only`, module-level source-hash cache.

## Impact

- **Affected code**: Creates a new Rust crate tree for the Nous compiler (reference implementation per bootstrap design D8). No existing code is modified; the bootstrap change produced no code.
- **APIs**: Produces the first concrete `nous build` CLI surface. Fixes the on-disk shapes of the per-module `.py` / `.pyi` / source-map outputs and the single compiled-artifact bundle that later `runtime`, `tooling`, and `toolchain` implementation changes will consume.
- **Dependencies**: Pulls in Astral's `ruff_python_parser` crate and the surrounding ruff workspace crates (`ruff_python_ast`, `ruff_source_file`). Exact version pinning is an implementation detail for tasks.md, not a capability requirement.
- **Systems**: Produces the first reviewable compiler. Does NOT yet produce a runnable Nous program — the emitted `.py` imports `nous.runtime`, which lands in a subsequent `implement-runtime-mvp` change.
- **Users**: Developers can run `nous build` on a `.nous` source that uses v1-surface constructs and inspect the generated `.py`, `.pyi`, and source map. Running the emitted Python requires a runtime that does not yet exist; v1 compiler output is reviewable but not yet runnable end-to-end.
