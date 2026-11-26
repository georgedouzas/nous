# arxiv-triage

The v1 acceptance test bed for the Nous language. Classifies 50 arXiv abstracts by subfield and methodology, extracts dataset + metric when the methodology is empirical, and buckets per subfield.

- Specification: [acceptance-arxiv-triage](../../openspec/changes/acceptance-arxiv-triage/)
- Gates: see `GATES.md`
- Corpus: `corpus.json` (50 abstracts, 10 per subfield) and `truth.json` (ground-truth `Field` tag per abstract)
- Program: `src/{types,agents,workflow}.nous`
- Tests: `tests/{test_agreement,test_replay_lock,test_budget_prefix}.nous`
- Golden run log: `tests/logs/golden.log`

## Status

Not yet implemented. This skeleton establishes the directory layout; files land as the five v1 implementation changes complete.
