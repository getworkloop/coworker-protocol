# Short decimal parser experiment

The public integer round trip for `999` spent most of its time in the ordinary number parser. Extend the existing guarded binary-parser bridge with a bounded, plain-Bel decimal path for one to three unsigned digits. It verifies the live base is still ten canonical unary cells and returns nil to the public parser for other inputs. The existing `buildnum` constructs the result.

Comparison: clean main `ff4a497`, macOS arm64, optimized Nix builds, registered `benchmark-0-micro.rbel.md`, unchanged checked expression. Five groups of three baseline-against-baseline pairs gave a largest absolute group median of 5.10%, so the screening threshold was set to 5.2% before measurement. Five candidate groups all improved; their median paired group change was -78.74%. Ten fresh alternating confirmation pairs all improved, with a -78.78% median paired change.

| Workload | Baseline median | Candidate median |
| --- | ---: | ---: |
| Integer round trip 999 | 16.984 ms | 3.606 ms |
| Integer round trip 1000 | 0.562 ms | 0.570 ms |
| Integer round trip, large negative | 0.781 ms | 0.784 ms |

The 999 case remains above the 1 ms target. In ten 0-micro confirmation pairs, no case had a median regression greater than 10% with at least eight pairs regressing by more than 10%. Five paired nano and REPL/reader runs found no repeated regression over 10%; reader-only paste was 0.747 to 0.748 ms, checked submission 16.662 to 16.664 ms, and a bootstrap closure call approximately 0.28 microseconds on both builds. Raw paired results are in the adjacent `aa-grouped-47f.json`, `screen-grouped-47f.json`, `confirm-47f.json`, `nano-47f.json`, and `repl-47f.json`.

The native suite passed 372 tests; the targeted decimal test passed under Wasm. A direct baseline/candidate comparison matched 1,000 three-digit strings and nine shorter forms (`differential-47f.json`). Seventeen sampled rebinding, malformed-input and identity cases matched (`mutation-47f.json`). The focused test also checks fresh numerator and imaginary parts, shared unit tail, cyclic input, a mutated radix, and a rebound digit helper. The whole five-sample benchmark suite and full disabled-optimization parity remain unverified.

Five more alternating pairs covered prepared graph lookups and authorization, text serialization, source matching, and 616-byte and 2 KiB file reads. None showed a median paired regression over 10% in at least four of five pairs. Several cases already exceeded their assigned targets on the baseline; this comparison does not claim those targets were met. Raw samples are in the adjacent `guard-*-47f.json` files.
