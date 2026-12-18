set -eu
source setup.sh
n=$1
name=join-$n
export RBEL_GRAPH_CACHE=$PWD/cache-$n
python3 -u host.py workloads/$n.sqlite binary "$name" joins > "$name.log"
# A deliberately corrupt copy exercises the real full replay path.
miss=$(mktemp -d "$PWD/artifacts/invalid.XXXXXXXX")
cp "$RBEL_GRAPH_CACHE/key" "$miss/"
head -c 64 "$RBEL_GRAPH_CACHE/state" > "$miss/state"
RBEL_GRAPH_CACHE="$miss" python3 -u host.py workloads/$n.sqlite binary fallback-$n fallback > fallback-$n.log
diff <(grep '^proof' "$name.log") <(grep '^proof' fallback-$n.log)
echo "$n matched all four streams"
