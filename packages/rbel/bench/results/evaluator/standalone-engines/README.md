# Standalone RBEL programs across Wasm engines

The recursive collector reached the 1 ms first-call target on both eager V8 and Wasmtime. The fraction expression still took 54.4 and 54.1 ms respectively. Use default Node/V8 for routine evaluator experiments. The existing benchmark history uses that configuration. Track the first call on an initialized VM against the 1 ms goal and report warm latency alongside it. Revisit other engines when startup behavior or a deployment choice becomes the question. [Measurements, ranges, guest hashes, counters, and samples](measurements.json)

## Execution on a ready VM

Each entry gives **first call / warm call in milliseconds**. These are standalone compiled Bel programs at revision `fa58eeabc4ea` on an Apple M4 Max. Each configuration ran in four fresh processes in balanced order. Each process measured the first call, ran three warmups, then measured five warm calls. Warm figures are medians of process medians. The collector also checked the eight coin flips following its first result.

| Program | Node / V8 | Node / eager V8 | Rust / Wasmtime | Rust / Wasmi |
| --- | ---: | ---: | ---: | ---: |
| Recursive random collector | 1.23 / 0.149 | 0.231 / 0.140 | 0.190 / 0.106 | 5.48 / 4.18 |
| Ten seeded digits | 0.627 / 0.130 | 0.180 / 0.134 | 0.158 / 0.094 | 4.76 / 3.77 |
| Three-way swap | 8.50 / 2.66 | 5.66 / 2.62 | 3.68 / 3.17 | 133.1 / 131.3 |
| Fraction addition and division | 58.2 / 50.8 | 54.4 / 50.5 | 54.1 / 53.8 | 2,026 / 2,034 |
| Printing with prs | 45.6 / 36.1 | 40.4 / 36.2 | 48.3 / 47.4 | 2,281 / 2,280 |

All four configurations ran identical bytes and arguments for each row, with seed 0, 4,194,304 initial guest pairs, and the same guest and host slot counts. The timers surround the exported `choose_args` call with its arguments already encoded and rooted. Each host checked all observed guest returns, the pair contents used to decode every result, and evaluator counters against the same trace. The fraction discarded 537,884 evaluator steps on its first call. Printing discarded 796,471. Those counts matched across engines. For these two programs, an evaluator change that avoids discarded work is a better next experiment than an engine switch. The preceding trials traced the fraction’s recursive list walks and the printer’s late fallback on writes. [Arena and write experiments](../standalone-arena-writes-collector/README.md)

Node v26.12.0 used V8 defaults or `--no-wasm-lazy-compilation`. The Rust release runner used Wasmtime 40.0.2 through its C API and Wasmi 2.0.2 with the same portable-dispatch build features as libcwr. The comparison used unmetered Wasm and the benchmark heap across hosts. At the time of these measurements, the libcwr policy host enabled fuel metering and applied smaller memory limits. [libcwr host](https://github.com/getworkloop/wlp-mono/blob/362567a69c626ae265d37fc1381d51da28860bbb/packages/libcwr/src/lib.rs#L50) · [Policy instance configuration](https://github.com/getworkloop/wlp-mono/blob/362567a69c626ae265d37fc1381d51da28860bbb/packages/libcwr/src/values.rs#L44) · [Wasmtime C API](https://docs.wasmtime.dev/c-api/wasm_8h_source.html)

All engines used the portable ahead-of-time body path (`rbel_live_mode(1)`). A separate Node run also exercised the host-assisted live linker and checked the same outputs. On the fraction, the Node linker control took 51.2 ms warm and portable mode took 50.6 ms. The collector issued zero live recompiles in the normal Node configuration.

## Startup cost

Fresh-process times below are in milliseconds for the collector. The clock began after reading the module bytes and verification data. The last column includes module preparation, instance creation, loading the Bel library, and the first workload call. Wasmtime also constructs its engine and store during module preparation. Each column uses its own median.

| Engine | Module preparation | Instance creation | Runtime allocation | Bel initialization call | Through first result |
| --- | ---: | ---: | ---: | ---: | ---: |
| Node / V8 | 2.40 | 0.325 | 51.8 | 260.5 | 317.9 |
| Node / eager V8 | 22.7 | 0.360 | 13.3 | 249.9 | 287.8 |
| Rust / Wasmtime | 960.1 | 0.188 | 8.10 | 218.6 | 1,187 |
| Rust / Wasmi | 12.2 | 0.501 | 240.6 | 9,824 | 10,081 |

Wasmi defaults to lazy translation to interpreter bytecode. With eager translation its collector took 4.72 ms first and 4.27 ms warm in three additional processes.

## Native Rust evaluator

The repo also has an independent Rust implementation of Bel. This probe initialized its published bootstrap, loaded the same wrapper body, and timed evaluation of the pre-parsed `(run 'sample)` form in a release build. Every successful result was checked against the expected Bel value outside the timer. The native bootstrap evaluator has no host implementation of the coin primitive, so this comparison covers deterministic programs. The Rust evaluator has its own reader, value representation, limits, and shortcuts, including one for symbol ordering. [Native evaluator](../../../../implementation/native/readme.md) · [Source shortcuts](../../../../implementation/native/src/eval/native_shortcuts.rs)

| Program | First / warm, ms | Expected value checked |
| --- | ---: | ---: |
| Three-way swap | 1,583 / 1,564 | `(b c a)` |
| Symbol comparison | 1.59 / 1.20 | `t` |

The default evaluation-depth limit of 512 stopped both the fraction and printing probes. At a batch depth of 4,096 the fraction reached the step limit. Printing returned the expected characters in 1.53 s on one first call at that depth.

## Reproduce

First build the guest modules using the previous [standalone benchmark kit](../standalone-arena-writes-collector/README.md#reproduce). These commands assume `pkg` names that checkout’s absolute `packages/rbel` path, `wasm` names the resulting build directory, and the environment variable `WASMTIME_LIB_DIR` names the directory containing the Wasmtime C API library. [Engine replay kit](replay.tar.gz)

```sh
work=$(mktemp -d)
tar -xzf "$pkg/bench/results/evaluator/standalone-engines/replay.tar.gz" -C "$work"
cd "$work/engines"
ln -s "$pkg/literate" literate
ln -s "$pkg/../.." upstream
python3 manifest.py "$wasm"
cargo build --release --locked --features wasmtime-c
python3 compare.py
python3 link-check.py
python3 compare.py --engines wasmi-eager --cases collector --rounds 3 --out wasmi-eager.json
CARGO_TARGET_DIR="$PWD/target" cargo build --release --locked --manifest-path native/Cargo.toml
python3 native-trials.py "$wasm/sources"
python3 native-depth-check.py "$wasm/sources"
```
