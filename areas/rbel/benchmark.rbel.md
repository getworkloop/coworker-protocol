# RBel benchmarks by latency target

Each workload keeps its assigned bucket across runs. Report the median and range from five samples on the same machine. The `0-nano` and `0-micro` buckets distinguish the intended scale and currently share a strict target below 1 ms. The other limits are inclusive. The 1 ms and 20 ms buckets retain their 1 ms and 5 ms reporting buffers. The `long` bucket has no latency cap.

| Bucket | Target | Workloads |
| --- | --- | --- |
| `0-nano` | Below 1 ms | [Tiny fixed-work cases](benchmark-0-nano.rbel.md) |
| `0-micro` | Below 1 ms | [Short evaluator, reader, and printer cases](benchmark-0-micro.rbel.md), [prepared graph lookups](benchmark-graph-micro.rbel.md), and [small JSON decoding](benchmark-json-decode-micro.rbel.md) |
| `1ms` | 1 ms (+1 ms buffer) | [REPL submissions and large pastes](benchmark-1ms.rbel.md), [graph authorization and resource reads](benchmark-graph.rbel.md), [Echo last and missing searches](../../areas/performance/projects/rbel-performance/benchmarks/echo-probe/benchmark-echo-search.rbel.md), [public text serialization](benchmark-text.rbel.md), [JSON decoding](benchmark-json-decode.rbel.md), [ordered source matching](benchmark-source-match.rbel.md), [616-byte file reads](benchmark-read-text-1ms.rbel.md), and [one-byte file reads](benchmark-read-text-one.rbel.md) |
| `10ms` | 10 ms | [10 ms cases](benchmark-10ms.rbel.md) and [2 KiB file reads](benchmark-read-text-10ms.rbel.md) |
| `20ms` | 20 ms (+5 ms buffer) | [Fresh CLI invocations and complete Dungeon moves](benchmark-slow.rbel.md) |
| `100ms` | 100 ms | [100 ms cases](benchmark-100ms.rbel.md) |
| `1s` | 1 s | [Real REPL startup](benchmark-1s.rbel.md) |
| `10s` | 10 s | [10 s cases](benchmark-10s.rbel.md) |
| `1min` | 1 minute | [Adventure load](benchmark-1min.rbel.md) |
| `long` | Uncapped | [Workloads expected to take more than a minute](benchmark-long.rbel.md) |

Run a bucket with `direnv exec . ./coworkers/rbel-bootstrap/bench.sh <bucket>` or pass `all` to report every bucket, including empty ones. The `over-20ms` selector still runs the two original workflow phases. Running with no argument also builds and times the optimized correctness suite five times.

The [experiment runner](../../areas/performance/projects/rbel-performance/pipeline/README.md) calls `bench.sh --prebuilt TESTS NATIVE` with the optimized test and profile-guided executables it just built for the same checkout. This runs the complete correctness suite once. Both modes take five samples of every performance workload. Both use the suite executable for the Dungeon replay through the real Nix and RBel launcher, including the normal source fingerprint. The launcher leaves its shared cache alone.

Run only the checked [616-byte](benchmark-read-text-1ms.rbel.md) and [2 KiB](benchmark-read-text-10ms.rbel.md) file reads with `direnv exec . ./coworkers/rbel-bootstrap/bench.sh read-text`. They also run in their assigned buckets and the full suite.

For a single document sample, use `./coworkers/bin/rbel --benchmark areas/rbel/benchmark-0-micro.rbel.md`. The document command emits seconds per operation. The suite report uses nanoseconds, microseconds, milliseconds, or seconds according to the bucket.

The JSON decoding case runs twice per sample: once to check the result and once under the timer. Five samples add roughly 4 seconds of decoding on the measured machine. Run `./coworkers/bin/rbel --benchmark areas/rbel/benchmark-json-decode.rbel.md` for a single focused sample. Runtime varies by machine and load.

The opt-in [nested JSON reply printer benchmark](benchmark-print-json-reply.rbel.md) uses the 1 ms text serialization target. Run that document directly to measure the full flat result from the REPL load investigation.

The opt-in [large integer benchmarks](benchmark-large-integers.rbel.md) measure decimal interchange and report a comparison of ordinary workloads against a pre-change build.

## Sampling

Choose a warm benchmark bucket by the expected work inside its timer. Keep larger guardrails such as authorized reads and complete Dungeon moves alongside isolated VM cases. For examples of workload selection, exact PTY comparison and profiling, see the [performance experiment protocol](../../areas/performance/projects/rbel-performance/experiment-protocol.md).

When comparing revisions, use the same machine, optimized build profile, inputs, and iteration counts. Take five samples and report the median and range for each ID. Build before timing. Check the expected result outside the timed region for the batched workloads. Keep the full test-suite timing as an end-to-end check alongside these examples. The suite runs the language correctness cases in [tests.rbel.md](tests.rbel.md) as well as the Rust tests.

## Benchmark runner

The shell entry point executes this block from the repository root.

```sh benchmark-runner
set -eu
build_dir=$(mktemp -d)
trap 'rm -rf -- "$build_dir"' EXIT
trap 'exit 1' HUP INT TERM

tier=all
binary=./coworkers/bin/rbel
runs=
case "$#:${1-}" in
    0:)
        runs="1 2 3 4 5"
        ./coworkers/rbel-bootstrap/build.sh "$build_dir/tests" --test
        ./coworkers/rbel-bootstrap/build.sh "$build_dir/rbel"
        binary="$build_dir/rbel"
        ;;
    3:--prebuilt)
        # Keep executable paths the same length across differently named trials.
        runs=1
        cp "$2" "$build_dir/tests"
        cp "$3" "$build_dir/rbel"
        binary="$build_dir/rbel"
        ;;
    1:*) tier=$1 ;;
    *) echo 'usage: bench.sh [all|bucket|read-text|--prebuilt TESTS NATIVE]' >&2; exit 2 ;;
esac

if [ -n "$runs" ]; then
    if [ "$runs" != 1 ]; then
        printf 'Five optimized suite runs (seconds, excluding compilation)\n'
    fi
    for run in $runs; do
        if ! output=$("$build_dir/tests"); then
            printf '%s\n' "$output" >&2
            exit 1
        fi
        seconds=$(printf '%s\n' "$output" | awk '/^test result: ok\. [1-9][0-9]* passed; 0 failed; .* 0 filtered out; finished in / { sub(/s$/, "", $NF); print $NF }')
        case "$seconds" in
            ''|*[!0-9.]*) printf 'Could not read test duration\n' >&2; exit 1 ;;
        esac
        if [ "$runs" = 1 ]; then
            printf 'Correctness (one run): %s s\n' "$seconds"
        else
            printf 'Run %s: %s s\n' "$run" "$seconds"
            printf '%s\n' "$seconds" >> "$build_dir/suite.times"
        fi
    done

    if [ "$runs" != 1 ]; then
        LC_ALL=C sort -n "$build_dir/suite.times" | awk '
            NR == 1 { min = $0 }
            NR == 3 { median = $0 }
            NR == 5 { printf "Suite median %s s (range %s–%s s)\n", median, min, $0 }
        '
    fi
fi

python3 - "$tier" "$binary" "$build_dir" <<'PYTHON'
import json
import re
import subprocess
import sys
from collections import defaultdict
from decimal import Decimal
from pathlib import Path
from typing import NamedTuple


class Bucket(NamedTuple):
    limit: str | None
    unit: str
    scale: int
    documents: tuple[str, ...]
    phases: tuple[str, ...] = ()
    buffer: str = "0"
    exclusive: bool = False


buckets = {
    "0-nano": Bucket("0.001", "ns", 10**9, ("benchmark-0-nano.rbel.md",), exclusive=True),
    "0-micro": Bucket("0.001", "µs", 10**6,
                      ("benchmark-0-micro.rbel.md", "benchmark-graph-micro.rbel.md", "benchmark-json-decode-micro.rbel.md"), exclusive=True),
    "1ms": Bucket("0.001", "ms", 1000, ("benchmark-1ms.rbel.md", "benchmark-graph.rbel.md", "../../areas/performance/projects/rbel-performance/benchmarks/echo-probe/benchmark-echo-search.rbel.md", "benchmark-text.rbel.md", "benchmark-json-decode.rbel.md", "benchmark-source-match.rbel.md", "benchmark-read-text-1ms.rbel.md", "benchmark-read-text-one.rbel.md"), buffer="0.001"),
    "10ms": Bucket("0.010", "ms", 1000, ("benchmark-10ms.rbel.md", "benchmark-read-text-10ms.rbel.md")),
    "20ms": Bucket("0.020", "ms", 1000, ("benchmark-slow.rbel.md",),
                   ("examine_bell", "leave_crypt"), buffer="0.005"),
    "100ms": Bucket("0.100", "ms", 1000, ("benchmark-100ms.rbel.md",)),
    "1s": Bucket("1", "s", 1, ("benchmark-1s.rbel.md",), ("startup",)),
    "10s": Bucket("10", "s", 1, ("benchmark-10s.rbel.md",)),
    "1min": Bucket("60", "s", 1, ("benchmark-1min.rbel.md",), ("load_prepared_adventure",)),
    "long": Bucket(None, "s", 1, ("benchmark-long.rbel.md",)),
}


def label(seconds, bucket):
    limit = Decimal(bucket.limit)
    buffer = Decimal(bucket.buffer)
    if seconds < limit or (seconds == limit and not bucket.exclusive):
        return "meets target"
    if buffer and seconds <= limit + buffer:
        return "uses buffer"
    return "exceeds buffer" if buffer else "exceeds target"


def replay():
    command = [sys.executable, str(driver), str(replay_path)]
    if binary != "./coworkers/bin/rbel":
        command.extend(["--prebuilt", str(Path(binary).resolve())])
    subprocess.run(command, stdout=subprocess.DEVNULL, check=True)
    result = json.loads(replay_path.read_text(), parse_float=Decimal)
    if not result["completed"] or result["provider_calls"]:
        sys.exit("Dungeon REPL run failed")
    return {record["phase"]: record["elapsed_seconds"] for record in result["phases"]}


read_text_documents = {
    "1ms": ("benchmark-read-text-1ms.rbel.md",),
    "10ms": ("benchmark-read-text-10ms.rbel.md",),
}

selector, binary, scratch = sys.argv[1:]
if selector == "all":
    selected = tuple(buckets)
elif selector == "read-text":
    selected = tuple(read_text_documents)
elif selector == "over-20ms":
    selected = ("1s", "1min")
elif selector in buckets:
    selected = (selector,)
else:
    sys.exit(f"usage: bench.sh [all|{'|'.join(buckets)}|over-20ms|read-text]")

driver = Path("projects/cwp-launch/repro-dungeon-repl.py")
replay_path = Path(scratch) / "replay.json"
replay_needed = any(buckets[name].phases for name in selected)
if replay_needed:
    replay()

example_fence = re.compile(r"^```rbel[ \t]+[^\n]*?(?<!\S)example(?=[ \t]|$)", re.MULTILINE)


def benchmark_documents(filenames):
    for file in filenames:
        path = Path("areas/rbel") / file
        if example_fence.search(path.read_text()):
            yield path


documents = {
    name: tuple(benchmark_documents(
        read_text_documents[name] if selector == "read-text" else buckets[name].documents
    ))
    for name in selected
}
results = {name: defaultdict(list) for name in selected}
for run in range(5):
    measurements = {name: [] for name in selected}
    for name in selected:
        for path in documents[name]:
            output = subprocess.check_output([binary, "--benchmark", str(path)], text=True)
            for line in output.splitlines():
                identifier, seconds = line.split()
                measurements[name].append((identifier, Decimal(seconds)))

    workflow = replay() if replay_needed else {}
    for name, rows in measurements.items():
        rows.extend((phase, workflow[phase]) for phase in buckets[name].phases)
        identifiers = {identifier for identifier, _ in rows}
        if len(identifiers) != len(rows) or (run and identifiers != results[name].keys()):
            sys.exit(f"Duplicate or inconsistent benchmark IDs in {name}")
        for identifier, seconds in rows:
            results[name][identifier].append(seconds)

for name in selected:
    bucket = buckets[name]
    heading = "Tracking tier" if bucket.limit is None else "Target tier"
    print(f"\n{heading} {name} (median and range, {bucket.unit}/op)")
    if not results[name]:
        print("No workloads assigned.")
    for identifier, samples in sorted(results[name].items()):
        low, _, median, _, high = sorted(samples)
        status = f" [{label(median, bucket)}]" if bucket.limit is not None else ""
        print(f"{identifier} {median * bucket.scale:.6f} "
              f"({low * bucket.scale:.6f}–{high * bucket.scale:.6f}){status}")
PYTHON
```
