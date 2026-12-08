# RBel interactive baseline and native PGO

On clean main `51b4d6c7349109ea2426ebe6259dc3e3e17d0398`, the original provider-free Dungeon moves remain above the 20 ms target. Ten stock sessions after a prime had medians of 77 ms for examining the bell and 83 ms for leaving the crypt, measured from PTY submission to the next prompt. Timings are rounded to milliseconds on the local reference machine.

The existing **opt-in** native profile-guided build was compared with stock using five alternating screen pairs followed by ten fresh alternating confirmation pairs. Both use the same clean source and the checked-in training fixtures; the Dungeon replay was not used for training. All confirmation inputs and rendered outputs matched, with no provider calls. Each of the ten pairs improved on both moves.

| Phase | Stock median | PGO median |
| --- | ---: | ---: |
| Examine bell | 78.5 ms | 61.5 ms |
| Leave crypt | 84.0 ms | 64.5 ms |
| Load adventure | 8.222 s | 6.379 s |
| Direct executable first prompt | 17 ms | 15 ms |

The stock and PGO binaries had SHA-256 `9be1d13a389deb359e714f9d93dd6efdd62a67016b4d33acb7f42b275c4b1f00` and `e697e346f9609be0bbdc9786ddb5a12218b1cd8b9d273f2106643b22db80840c`, built with the pinned Rust 1.100.0 and LLVM 23.1.5. Use the existing replay driver at [ordinary-macro-and](../dungeon-moves/ordinary-macro-and/replay-prebuilt-short-shutdown.py), comparing executables built with the normal command and the documented `--native-pgo` command. [Samples](samples.json) retain phase timings and hashes of each submission and output.

A five-pair guardrail sweep passed all 85 expectations per arm, with no median regression over 10% or newly missed target. Reader-only was 0.718 → 0.601 ms, checked 256-example submission 12.442 → 9.784 ms, and checked single example 0.326 → 0.259 ms. The nano document is part of PGO training; other measured graph, CLI and checked cases are separate. [Guardrail medians](guardrails.json). Five cached launcher pairs after a prime gave median first-prompt times of 887 ms stock and 819 ms PGO; both met the one-second target.

This records an existing build option, not a change to the default launcher or a new 20 ms result. Exploratory operand decoding, branch selection and a diversified PGO training mix did not meet their predeclared noise-adjusted screens and were set aside. A PGO CPU sample pointed to broad evaluator dispatch and allocation work, but did not isolate a validated next optimization.
