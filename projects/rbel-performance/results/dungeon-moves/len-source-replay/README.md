# Original-source len replay

Status: initial screen passed; full confirmation is running. Frozen runtime commit `a145b23000fc7f023033c29725100b76c4f0539f` is based on merged main `dca1e8a`. The executable control from `18d5eb1` has identical runtime source to that main. Binary digests are in validation-metadata.json.

The production change is two membership additions in library.rs. They let the existing guarded VM group replay the already Bel-parsed, unchanged PG definition of len and its existing private dependencies. There is no Rust length algorithm, generated len native plan, replacement Bel definition, or protected source change. Eleven focused semantic checks pass. Tests cover exact source/body, public zero identity and aliases, nonzero freshness, transitive helper guards, dynamic/lexical shadowing, source mutation, improper-input error payloads, queue mutation and repaired cyclic spines.

## Initial paired screen

Five alternating samples use the exact official len-eight-symbols-dynamic case: prepared eight-symbol input, original lock/err bindings, ten timed calls per sample, and canonical numeric result 8. Every expectation passed. Median baseline 56.879150 ms; candidate 8.155933 ms, 85.660944% faster. The 1 ms target is still missed. The raw samples, exact fixture and runners are retained alongside summaries.

Three alternating controls all passed: empty 0.412295 → 0.137595 ms; 32-item plain 229.889058 → 31.882479 ms; 32-item dynamic 234.734817 → 31.966563 ms. No samples were discarded.

## Fixture corrections

Initial failed logs are intentionally retained. Returning error handlers resume an improper len computation and loop in the baseline too; error-parity probes now use nonlocal handlers, while the primary keeps its original returning handler. The original scheduler fixture incorrectly treated private fu as a public binding; its corrected runtime-form fixture uses the actual public len descriptor and queued worker. These are fixture corrections, not weakened workloads or production fixes.

## Pending confirmation

Full native/Wasm checks, all 62 official document cases in five alternating pairs and an excluded prime plus five real Dungeon pairs must finish before retention. The real workflow must preserve exact submissions/rendered output, complete without providers, and retain the end-to-end 20 ms target. Initial screen results do not establish those claims. Absolute scratch paths in runners record original provenance and require adaptation for reuse.
