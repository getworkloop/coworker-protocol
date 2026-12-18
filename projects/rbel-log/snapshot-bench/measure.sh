set -eu
source setup.sh
for n in "$@"; do
  export RBEL_GRAPH_CACHE=$PWD/cache-$n
  for i in 1 2 3; do
    name=listen-$n-$i
    python3 -u host.py workloads/$n.sqlite binary "$name" listen > "$name.log"
    cat "$name.log"
  done
done
