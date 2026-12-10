set -eu
cd /Users/randallb/code/getworkloop/coworker-protocol--json-decode-benchmark
base="$HOME/.cache/coworker-protocol/rbel/1563cc09113f9a156c0538bc346bbcd2de8a1a89a2d29b7f8efbaf52a7acba41"
candidate="$HOME/.cache/coworker-protocol/rbel/bf6f5c41edbe2d5147c1972bb1882b9857340ac17577c642f2966d8723a7e68b"
for n in {1..5}; do
 if (( n % 2 )); then order="candidate base"; else order="base candidate"; fi
 for arm in $=order; do
  print -- "PAIR $n $arm"
  if [[ $arm == base ]]; then "$base" --benchmark areas/rbel/benchmark-0-micro.rbel.md; else "$candidate" --benchmark areas/rbel/benchmark-0-micro.rbel.md; fi
 done
done
