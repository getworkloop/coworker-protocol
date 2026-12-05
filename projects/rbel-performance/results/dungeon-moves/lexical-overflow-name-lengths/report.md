# Trial T. Skip impossible lexical overflow probes

Compare the original merged #93 release with a two-file VM change. Inline bindings keep their current equality rules. For the overflow Bindings table, insertion and image restore record length modulo 64. A missing bit proves no name can match by string equality. A present bit leaves the ordinary hash table lookup in place. The startup image wire format and authored Bel source are unchanged.

## Prepared screen and live coverage

A separate observer matched the frozen provider-free replay. Out of 336,778 and 371,136 misses in nonempty lexical overflow tables, length excluded 289,778 on bell and 319,198 on exit (86.0% each). It left 47,000 and 51,938 equal-length or modulo-collision misses, and 113,281 and 123,332 true overflow hits.

The prepared zero-argument closure captures three names before timing and returns a global result. Five alternating pairs gave 71 → 63 ns on the primary (11.3%). The median paired saving was 8 ns. Four of five pairs improved. Based on the paired median deltas across the primary, miss, hit and empty controls, and weighting by the observer's exact frequencies, estimated net savings were 1.68 ms on bell and 1.83 ms on exit. This is a projection from component measurements. The projection covers lookup costs. Whole-move timings also include scope insertion, cloning, restore and layout effects.

| Prepared lookup | Baseline median | Candidate median | Median paired saving |
| --- | ---: | ---: | ---: |
| Different-length miss | 71 ns | 63 ns | 8 ns |
| Same-length miss | 74 ns | 78 ns | −3 ns |
| Overflow hit | 83 ns | 86 ns | −2 ns |
| Empty overflow | 60 ns | 61 ns | −1 ns |

## Original five warm pairs

All twelve terminals matched the reference, including the two excluded primes. Bell measured 115 → 113 ms and exit 127 → 124 ms. Both had a median paired saving of 2 ms. The bell improved in three pairs, tied once and slowed once. Exit improved in three pairs and slowed in two. Load improved in every pair, with separate medians of 10.371 → 9.928 s and a median paired saving of 441 ms. Both initial direct-binary prompt medians were 22 ms. Run one independent opposite-order cohort to check the move and load trends. [Prepared samples](paired/summary.json) · [Exact first cohort](moves/paired-savings.json)

## Independent confirmation

The second cohort reversed which executable ran first in alternating pairs and checked both executable hashes before replay. Bell measured 114 → 111 ms with a median paired saving of 4 ms. Exit measured 127 → 124 ms with a median paired saving of 3 ms. Load measured 10.346 → 9.995 s, saving a median 361 ms. Both prompt medians were 22 ms. All twelve terminals matched at all four phases.

Across the ten warm pairs, bell saved a median 2 ms and exit 2.5 ms. Each move was faster in seven pairs and tied once. Adventure load saved a median 393 ms and improved in every pair. The most recent confirmed candidate medians remain above 20 ms on both moves. The provider-free label describes the frozen fixture. It does not come from a measuring counter. [Opposite-order cohort](moves-repeat/paired-savings.json) · [All paired differences](combined-paired-savings.json)

The measured parent was merged #93 `d48d891659ef157a52ab2a023d976cc9fbd9bc54`. The candidate has source commit `bfc71d930e98289bae2f87f56350b4dbfab08e55`, tree `eb80b81906c6b7fc701943f13e25d4451c881bf4`, and a byte-identical copy of both changed files in the release build input. [Measured hashes](binaries.sha256)

## Correctness and portability

The native suite passed all 262 tests. Three focused tests each passed with AOT enabled and disabled, covering cloned lexical scopes, shadowing and rebinding, and round-trip startup images with shared overflow captures. On WASI, ten focused tests passed with AOT enabled and ten passed with it disabled. The wider suite passed all 830 expectations across 83 IDs with zero new target misses. Five timings exceeded the 10% comparison flag with overlapping ranges. Fraction formatting was 8.1% slower and was included in the exact-byte repeat alongside the five flags. [Native results](native-full.log) · [WASI enabled](wasi-enabled.log) · [WASI disabled](wasi-disabled.log)

The cached launcher medians were 0.904 and 0.911 s. Both met the 1 s target, and all ten warm prompt captures matched byte for byte. [Wider raw runs](wider-raw/) · [Launcher summary](launcher/startup-summary.json) · [Warm prompt parity](launcher/prompt-parity.json)

The original short `append-prefix-512` batch had a repeatable timing flag. Its median went from 41.028 to 47.320 µs (+15.34%), slower in all five counterbalanced pairs. At 512 calls per timing sample, it went from 39.219 to 40.996 µs (+4.53%), slower in four pairs. Both lengths stayed within the configured 1 ms target. The short and long checks retain their own conclusions.

| Workload | Original recheck | Longer recheck |
| --- | ---: | ---: |
| Private two-operand `and` transformer | −3.10% | −15.91% |
| 512-cell prefix append | +15.34% | +4.53% |
| Loaded destructuring | −6.70% | −0.03% |
| Fraction addition | +3.04% | +1.26% |
| Integer formatting | −0.70% | +3.90% |
| Fraction formatting control | −8.73% | +3.86% |

The longer fraction-formatting control was slower in all five pairs. A warmed cache, a much larger batch and the original short batch each preserve separate latency boundaries. The two measured Dungeon cohorts and the consistent load gains support review. The release accepts the longer prefix append time on this sub-1 ms component in exchange for the repeated move and adventure-load gains. The prepared short batch retains its original three calls. [All recheck samples](recheck/0-micro/summary.json) · [Matched fixtures](recheck/prepare.py)

The filtering change is in the VM because lexical table lookup and image restoration are implemented there. The same code handles every Bel closure. The 512-element append remains in the official suite as a control. The measured three-call and 512-call conditions, with the same prefix in both, each have five pairs. Across the 83 existing document IDs, 72 baseline and 73 candidate workloads met their assigned targets. [Exact observer patch and checksum](length-observer.patch.json) · [Coverage](length-census.json) · [All paired document samples](wider-summary.json)

To repeat the release comparison, build each revision with the repository development shell and `sh coworkers/rbel-bootstrap/build.sh /absolute/path/to/executable`. Run the prepared fixture with each executable’s `--benchmark` option. From the checkout root, run `projects/rbel-performance/results/dungeon-moves/ordinary-macro-and/replay-prebuilt-short-shutdown.py` with a fresh output JSON path and the executable path. Alternate the run order and exclude the first run of each executable from the medians. The checked-in observer patch stores raw bytes as hex in its `bytes` field to preserve its SHA-256.
