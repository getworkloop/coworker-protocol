# Rejected certified private normal-macro cache

The candidate cached expansions of known private `and`, `or`, `case`, and flat-parameter `fu` macros while preserving normal macro tags. The preceding unsafe upper-bound screen is recorded separately in `../private-macro-screen/`; these trials add a bundled-source trust certificate, protected dependency epochs, ten lexical consumer checks, no serialized normal caches, and conservative FU admission.

The baseline runtime is 9cc3884. Merged main d1b9221 adds documentation and benchmark artifacts without changing that runtime. The original primary components are field/read sequence and literal two-write; each must improve at least 10%. Pair 0 primes both executables and is excluded. Five subsequent pairs alternate order. The input fixture and primary definition were kept unchanged across the trials.

| Trial | Field/read gain | Literal two-write gain | Outcome |
|---|---:|---:|---|
| First strict guards | 7.25% | 9.28% | Failed |
| Completion-only guard cleanup, initial screen | 10.1183% | 11.7447% | Provisional pass |
| Frozen 5797190, repeated original screen | 9.3891% | 9.9933% | Failed; rejected |

The final literal result is below 10%; it is not rounded into acceptance. The secondary withs result improved 12.43% in the final screen, but was not substituted for either original primary. Earlier single real-workflow screens were positive and are preserved; they do not override the primary gate. No full document or real-workflow confirmation followed the failed final screen.

`strict-first/`, `completion-cleanup/`, and `final-5797190/` preserve distinct candidate patches, raw per-pair component outputs, fixtures, runners, summaries, and available real-workflow transcripts. Absolute scratch paths in the original runners are retained as provenance. They must be adapted explicitly before rerunning. `final-5797190/candidate.patch` contains the complete rejected VM change relative to d1b9221, including the independently retained generic correctness fix.

`preceding-6d5ae5b/` contains the 190/190 native full-suite result (671.95 seconds) for the preceding frozen variant, not final 5797190. Final 5797190 passed its new generic regression, three static-filter tests, the existing changed-operand-shape image regression, and all 14 feature-specific macro-cache tests. Native/Wasm binaries for the final variant were built, but longer native and Wasm execution was stopped after its failed component screen. No claim of complete final-variant validation is made.

`source-audit-disabled/` proves that a harmless comment in non-REFERENCE `bootstrap-words.bel` compiled the new source-audit flag false while retaining 149 NATIVE entries and successfully attaching native plans. This check belongs to the preceding tree; the subsequent generic operand-revision fix does not change any certificate/compiler source. Raw focused test logs are included.

`freshness-fixtures/` preserves fixture discovery. The first destructured-FU underargs experiment reports a shared helper literal on both baseline and candidate, so its proposed freshness expectation was invalid. The valid typed-FU fixture creates both future closures before invoking either predicate: the baseline and conservative flat-FU candidate report fresh generated predicate syntax, while the unsafe broad cache reports shared syntax. All three outputs are retained.

`computed-operator-fixtures/` preserves a separate genuine correctness bug discovered during confirmation. A computed operator rewrites a source argument spine after operand capture. Normal AND caching exposed stale operands in the rejected candidate; static QUOTE already had the same bug on the baseline. The independent fix carries the operand-capture revision across operator evaluation and bypasses cache lookup/storage for a changed activation while preserving the transformer mutation contract. Final fixed outputs `(old new)` appear in `final-5797190/`; the original baseline and bad-candidate outputs remain alongside the fixtures. This generic fix is retained independently of the rejected optimization.

No executables, generated compiler output, full source archives, or build logs are included. The parent experiment log is maintained separately.

Raw output, fixture endings and unified-diff context retain their original spacing. Directory-local attributes exclude these captured artifacts from whitespace lint; production source and report prose retain normal checks.
