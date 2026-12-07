# First-call fallback in dynamic scopes

The opt-in compiler now defers a speculative closure call when the active dynamic bindings have no reusable cache signature and the caller still holds evaluated arguments in its local argument prefix. The same rule cut dynamic rebinding from **62 ms to 9.3 ms** and printing from **44 ms to 37–39 ms**. A user-written visitor with a caller-supplied list also improved in both batches. The fraction checkpoint is `d43f5d1fbe9a`. The measurement checkout at `7de7b091cb5a` adds the engine report and runbook. [Compiler change](../../../../experiments/compiled-effect-loops/backend.patch) · [Paired samples, counters and compatibility results](measurements.json)

## How much of the whole call can failure replay save?

Each entry gives median milliseconds for the first call in ten fresh, initialized Node VMs. Both sides of each pair used the same instrumented Wasm module, with replay switched off or on. A third process ran the uninstrumented checkpoint for each pair. Its failed attempts, discarded steps and guest allocations agreed with replay switched off.

| Workload | Batch A off → replay | Batch B off → replay | Median paired saving A / B |
| --- | ---: | ---: | ---: |
| `(< 'apple 'apply)` | 27.46 → 23.69 | 28.07 → 23.89 | 3.95 / 4.23 ms |
| `(prs 'what \ "he said")` | 44.67 → 27.73 | 44.65 → 28.13 | 16.75 / 16.67 ms |
| `record` with three calls to `pr` | 44.41 → 27.89 | 44.84 → 27.76 | 16.82 / 16.86 ms |
| Capture `number`, dynamically override `match`, then replace its global definition | 62.33 → 8.29 | 62.71 → 8.20 | 54.21 / 54.48 ms |

Replay learned one failure at a time. A fresh VM replayed the verified prefix and ran the next attempt normally to check that it really failed on that path. Before skipping, the probe checked the attempt number, closure, argument and environment signatures, dynamic context, mutation generation, current budget and body. A skip went through the normal evaluator fallback. The timer covered the whole exported call, including the extra work or savings downstream. It excluded learning, loading the plan, argument encoding and checking the result.

Symbol comparison skipped 78 failures, `prs` skipped 28 and `record` skipped 27. Rebinding had eight failures originally. After the fourth skip changed the fallback path, nine verified skips were needed to eliminate every failure. The strict replay completed with zero remaining failures and returned the expected values in every timed VM. Previously measured time *inside* failed symbol-comparison attempts was about 8 ms. The whole expression recovered about 4 ms. [Failure traces and prefix checks](traces.json)

## Two compiler experiments

1. **Restore the dynamic-read flag when a speculative call fails.** In the four-pair pilot, rebinding fell from 61.65 to 10.02 ms. One discarded trial read the temporary `match` binding. The enclosing region then suspended, and the fallback bypassed compiled execution 34,005 times in that dynamic scope. Restoring the flag stopped that cascade. `prs` measured 44.03 → 44.40 ms and symbol comparison 27.30 → 27.41 ms. We archived this variant.
2. **Defer a trial while arguments are still held by the caller in an uncacheable dynamic scope.** A closure can be reached again after its argument list has been materialized. Rebinding and both printing forms spent substantial time in these early attempts. We tested this rule by itself on the fraction checkpoint. It still permits the ordinary evaluator to complete the call or to reach compiled code at a later call boundary. The rule inspects runtime state and applies to library and user-defined functions. [Source patches and benchmark programs](replay.tar.gz)

| First call | Batch A checkpoint → compiler | Batch B checkpoint → compiler | Reduction A / B |
| --- | ---: | ---: | ---: |
| Symbol comparison | 27.23 → 27.06 | 27.50 → 27.51 | 0.6% / −0.1% |
| `prs` | 44.50 → 37.71 | 44.23 → 37.36 | 15.3% / 15.5% |
| `record` | 44.43 → 38.59 | 44.42 → 38.34 | 13.1% / 13.7% |
| Dynamic rebinding of `match` | 62.27 → 9.30 | 62.16 → 9.39 | 85.1% / 84.9% |
| User-defined visitor over 24 caller-supplied items | 45.75 → 44.31 | 45.94 → 44.29 | 3.2% / 3.6% |
| Three-way `swap` | 8.74 → 8.66 | 8.51 → 8.77 | 0.9% / −3.1% |
| Fraction | 0.575 → 0.559 | 0.587 → 0.563 | |
| Ten seeded digits | 0.596 → 0.613 | 0.613 → 0.620 | |

**Keep the second change in the opt-in compiler.** It cleared 25% in one workload family and 10% in a second in both batches. The two printing forms count as one family. The independent visitor calls a dynamically supplied function, updates a captured list, returns the items in reverse order, and calls the restored function. It improved in 19 of 20 pairs. The separate caller-owned and private-cell mutation controls showed no consistent first-call change. The `swap` median moved in opposite directions across batches and stayed inside each batch’s checkpoint range. All 20 first fraction calls and all 20 first digit calls stayed below 1 ms.

| Warm call | Batch A checkpoint → compiler | Batch B checkpoint → compiler |
| --- | ---: | ---: |
| Symbol comparison | 17.82 → 17.79 | 17.95 → 17.95 |
| `prs` | 35.74 → 28.08 | 35.72 → 28.25 |
| `record` | 35.57 → 28.28 | 35.66 → 28.04 |
| Dynamic rebinding | 56.89 → 3.39 | 56.41 → 3.40 |
| User-defined visitor | 43.61 → 41.56 | 43.55 → 41.61 |
| `swap` | 2.66 → 2.57 | 2.62 → 2.52 |

A separate calibration rotated two executions of the exact same checkpoint binary and one candidate through all six orders twice. The checkpoint medians were 8.455 and 8.559 ms, and the candidate median was 8.437 ms. Within a group, the two checkpoint measurements differed by 0.273 ms at the median. The candidate’s signed difference from their midpoint was +0.022 ms. Each call completed four compiled trials and allocated 261 guest pairs.

## What changed inside the calls

On rebinding, discarded steps held at 47,967 and the guest pair count fell from 431,301 to **1,861**. The discarded dynamic read no longer caused the enclosing evaluator to bypass compiled execution. All three values came back in order, `(t dynamic replacement)`, and the same VM repeated the operation after restoration.

On `prs`, discarded steps fell from 796,471 to **401,760** and the number of failed trials fell from 28 to 16. Guest allocations rose from 75,100 to 81,827 pairs as more work ran through the ordinary fallback. The `record` cross-check showed the same tradeoff. Symbol comparison retained all 78 failed attempts. The visitor eliminated one failed trial and allocated 311,176 pairs against 324,271. [Before and after profiles](traces.json)

The two-experiment breakpoint ends this batch. The next comparison is three-way `swap` and complex exponentiation, `(^w 2+3i 3)`. Both have long first calls even when all their speculative attempts succeed. [Evaluator performance runbook](../../../../../../memos/runbooks/rbel-evaluator-performance.md)

## Verification and reproduction

The two guides passed 217 and 253 executable assertions and displayed 13 results apiece. All 350 transcript outcomes matched the checkpoint, including its six known differences with the published examples. The candidate also matched 138 numeric graph or error comparisons, 144 resource-limit outcomes, 24 effect and rollback comparisons, 32 identity and mutation comparisons, and all seven dynamic binding fixtures. Thirty-five seeds reproduced all 350 digits and the 280 following coin flips. The visitor also accepted five other inputs on the same VM, including an empty list and a nested pair. External and private writes alternated on a shared cell and preserved its aliases.

Rebuilding through the performance checkout reproduced all nine measured compiler binaries byte for byte. Extracting the replay kit reproduced all 32 checkpoint, diagnostic and experimental binaries. A separate run using the updated checkout recovered the checkpoint, learned the failure plans again and reproduced the dynamic bypass and allocation counts. [Verification results and binary hashes](measurements.json)

The timed runs used default Node v26.12.0 with V8 14.6.202.34 on an Apple M4 Max, the normal live linker, seed 0, 4,194,304 guest pairs and 4,096 private pairs. Each measurement started a fresh process, compiled and instantiated the Wasm, initialized Bel through a separate entry branch, and encoded and rooted the input. The timer surrounded `choose_args`. After verifying the result, each real compiler comparison ran three warmups and five timed calls. Warm figures are medians of per-VM medians. Batches rotated workloads and reversed compiler order. The saved data retain each pair in order.

From `packages/rbel` in the performance checkout, with the normal bootstrap and opt-in Wasm toolchain installed, run the following commands. The driver also accepts a prepared fraction-checkpoint compiler. It can run just one comparison with `--suite oracle`, `--suite rollback` or `--suite boundary`. [Toolchain setup](../../../../experiments/compiled-call-chains/README.md#build-and-measure) · [Replay kit](replay.tar.gz)

```sh
work=$(mktemp -d)
tar -xzf bench/results/evaluator/compiled-dynamic-fallback/replay.tar.gz -C "$work"
python3 experiments/compiled-effect-loops/prepare.py "$work/compiler" --package "$PWD"
python3 "$work/replay/run.py" "$PWD" "$work/compiler" "$work/results"
```

To reproduce the per-call bypass counters and the two decisive rebinding prefixes, run the profile after the oracle suite.

```sh
python3 "$work/replay/profile.py" "$PWD" "$work/results"
```

Run the same-binary `swap` calibration after building the boundary comparison.

```sh
python3 "$work/replay/swap.py" "$work/results"
```
