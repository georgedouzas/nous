# Tasks

## 1. Artifact completeness

- [ ] 1.1 Confirm every capability declared in [proposal.md](proposal.md) has a corresponding `specs/<capability>/spec.md` file by running `openspec show bootstrap-nous-language --json` and verifying each of `compiler`, `language-core`, `type-system`, `runtime`, `stdlib`, `tooling`, `toolchain`, `python-compat` appears under `specs`.
- [ ] 1.2 Verify each spec file carries a `## Purpose` section of at least 50 characters by running `openspec validate bootstrap-nous-language --strict` and confirming no `purpose too brief` warnings fire.
- [ ] 1.3 Verify every requirement across the eight specs has at least one scenario with a WHEN and a THEN step by running `openspec validate bootstrap-nous-language --strict` and confirming no scenario warnings fire.

## 2. Internal coherence

- [ ] 2.1 Reconcile the runtime capability's log-entry fields (`call_id`, inputs hash, verdict, provenance, confidence, model id, cost, kind=semantic|side_channel) with the fields referenced by `type-system`, `stdlib`, `tooling`, `toolchain`, and `compiler`; verify by grep-checking that no spec references a field the runtime spec does not define.
- [ ] 2.2 Reconcile the semantic exception names (`Refusal`, `LowConfidence`, `Hallucinated`, `ToolTimeout`, `BudgetExceeded`, `ReplayDivergence`) across `runtime`, `stdlib`, `toolchain`, and `python-compat`; verify by grep-checking that every raised exception appears in the runtime spec's exception list.
- [ ] 2.3 Reconcile the Python-compat envelope (`value`, `provenance`, `confidence` named tuple visible to Python tools via `.pyi`) with the `type-system` capability's `Answer[T]` definition; verify by reading both specs end-to-end and confirming identical field names.
- [ ] 2.4 Reconcile the compiled-artifact fields (`format_version`, toolchain version, source content hash, call-id map, `.pyi` set) between `toolchain`, `compiler`, and `runtime`; verify by reading all three specs and confirming the compiler emits exactly what the runtime consumes.
- [ ] 2.5 Reconcile the reject-list between `compiler`, `python-compat`, and `toolchain`; verify by listing the rules in each spec and confirming they agree verbatim.
- [ ] 2.6 Confirm the [design.md](design.md) Decisions D1–D7 each map to at least one requirement in the specs (D8 scopes the reference implementation only and does not anchor capability requirements); verify by listing, per decision D1–D7, the specific requirement headings it anchors.

## 3. Planning handoff

- [ ] 3.1 Run `openspec validate bootstrap-nous-language` and verify it reports success.
- [ ] 3.2 Run `openspec show bootstrap-nous-language` and verify the printed summary lists proposal, design, eight spec files, and this tasks file.
- [ ] 3.3 Record the next implementation change's working title in this tasks file and verify by adding a one-line entry under section 4 below.

## 4. Successor implementation changes

- [ ] 4.1 Capture the title of the first implementation change that will land a runnable artifact — the minimal Nous runtime that executes a compiled artifact, writes a run log, and replays from it — and verify by writing one bullet below naming that successor change.
- [ ] 4.2 Capture the title of the first `compiler` implementation change — the Nous→Python compiler that elaborates `agent`, `semantic type`, and semantic control flow, assigns stable call-ids, and emits `.py` + `.pyi` + source map — and verify by writing one bullet below naming that successor change.
- [ ] 4.3 Capture the title of the first toolchain implementation change — `nous build` orchestrating the compiler, the determinism linter, and the artifact emission — and verify by writing one bullet below naming that successor change.
- [ ] 4.4 Capture the title of the first tooling implementation change — the pyright plugin and debugpy extension — and verify by writing one bullet below naming that successor change.
- [ ] 4.5 Capture the title of the first `python-compat` implementation change — the side-channel recording hooks over the declared Python stdlib surface — and verify by writing one bullet below naming that successor change.

## Workflow follow-up

- Archive this change via `openspec archive bootstrap-nous-language` once the review requirements are satisfied, which copies each delta spec into the main `openspec/specs/<capability>/spec.md`.
- After archive, kick off the first successor implementation change recorded in section 4, starting with `openspec-new-change` or `openspec-propose`.
