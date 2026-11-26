# Change: acceptance-arxiv-triage

## Why

The eight-capability Nous language is only interesting if the capabilities compose into a working program. Five implementation changes — `implement-compiler-mvp`, `implement-runtime-core`, `implement-toolchain-cli`, `implement-tooling-overlays`, `implement-python-compat-hooks` — each narrow their capability to a v1 surface, but none of them, on their own, proves the surfaces fit together. Reviewers of those PRs need an external yardstick: a realistic program that exercises every v1 primitive in a natural position and that carries an objective pass/fail signal.

This change pins that yardstick. It fixes:

- a public corpus (50 arXiv abstracts, 10 each across six subfields),
- a ground-truth file (arXiv's primary category per abstract),
- a reference Nous program that classifies subfield + methodology, extracts dataset-and-metric when the methodology is empirical, and buckets into per-subfield lists,
- twelve acceptance gates that the five implementation changes must satisfy, each gate owned by the capability it validates, and
- a CI integration so every PR to any implementation change runs the subset of gates it owns.

The gates cover both language-shape correctness (exhaustive `match` fails on a missing tag, `Answer[T]` unwrap-check fails on a missing site) and workflow correctness (replay makes zero model calls, adding one abstract triggers exactly one new call).

## What Changes

This change adds **no new capability requirements**. It adds a reference acceptance test bed that lives under `examples/arxiv-triage/` in the main Nous repo, owned by the toolchain change but exercised by every implementation change. To satisfy OpenSpec's requirement that every change delta at least one capability, this change records a single ADDED requirement under the `toolchain` capability pinning the reference acceptance test bed as a first-class toolchain deliverable; no runtime, compiler, or language behavior is affected.

The twelve acceptance gates, by owner:

| Gate | Primary owner |
|---|---|
| G-build | implement-compiler-mvp |
| G-run-fresh | implement-toolchain-cli |
| G-agreement | implement-runtime-core |
| G-replay-free | implement-runtime-core |
| G-incremental | implement-compiler-mvp |
| G-diff-clean | implement-toolchain-cli |
| G-sidechannel | implement-python-compat-hooks |
| G-budget-enforcement | implement-runtime-core |
| G-exhaustive | implement-compiler-mvp |
| G-unwrap | implement-compiler-mvp |
| G-pyright-plugin | implement-tooling-overlays |
| G-debugpy | implement-tooling-overlays |

## Impact

- Affected capabilities: all eight, as a dependent of their v1 implementations. One ADDED requirement on `toolchain` records the test bed as a deliverable; no other capability spec is modified.
- Affected code: adds `examples/arxiv-triage/` to the repo. Does not modify any existing module.
- Affected CI: each of the five `implement-*` PRs picks up its gate subset. Running the gates is additive; a gate's failure fails the corresponding PR.
- Affected dependencies: the test bed reads abstracts from a checked-in JSON file; it does not call out to the live arXiv API at test time. A one-shot `scripts/refresh_corpus.py` is permitted for curation.
- Not affected: no runtime, compiler, or toolchain behavior changes. The test bed is observational.

## Scope boundary

This change intentionally does NOT exercise surface the v1 implementation changes have already deferred:

- hybrid and validator modes for semantic types,
- `semantic while` and `semantic for`,
- `from python import X with wrapping(...)`,
- filesystem and network side channels,
- `nous diff` full behavior, `nous compact`, `nous attest`, and `--json` machine-readable output,
- trace viewer UI, cost profiler UI, and verdict replacement.

A follow-up acceptance test bed should be proposed once any of those surfaces lands.
