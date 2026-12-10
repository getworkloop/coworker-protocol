set -eu
base=/tmp/rbel-json-opt-172/baseline-checkout
candidate=/Users/randallb/code/getworkloop/coworker-protocol--json-decode-benchmark
for n in {1..5}; do
  if (( n % 2 )); then order="base candidate"; else order="candidate base"; fi
  for arm in $=order; do
    if [[ $arm == base ]]; then cd "$base"; else cd "$candidate"; fi
    for doc in benchmark-0-micro.rbel.md benchmark-slow.rbel.md; do
      print -- "PAIR $n $arm $doc"
      ./coworkers/bin/rbel --benchmark "areas/rbel/$doc"
    done
    print -- "PAIR $n $arm replay"
    python3 projects/cwp-launch/repro-dungeon-repl.py "/tmp/rbel-json-opt-172/replay-$n-$arm.json" >/dev/null
    python3 -c 'import json,sys; x=json.load(open(sys.argv[1])); assert x["completed"] and not x["provider_calls"]; [print(p["phase"],p["elapsed_seconds"]) for p in x["phases"]]' "/tmp/rbel-json-opt-172/replay-$n-$arm.json"
  done
done
