#!/bin/bash
# Exercise the operator flow offline with a stub gcloud.
set -euo pipefail
cd "$(dirname "$0")"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
export PATH="$tmp:$PATH" LOG="$tmp/log"
export SHA=4834cf581b9c94e67d9ae446cdc61175932d2d52
cat > "$tmp/gcloud" <<'STUB'
#!/bin/bash
echo "$*" >> "$LOG"
case $3 in
  create) [[ "$RESULT" != denied ]] ;;
  describe) echo '{}' ;;
  get-guest-attributes)
    if [[ "$RESULT" == failure ]]; then echo failed-build; exit; fi
    if [[ "$RESULT" == forbidden ]]; then echo "403 permission denied" >&2; exit 1; fi
    if [[ "$RESULT" == success && ! -f "$LOG.ready" ]]; then
      touch "$LOG.ready"
      echo "404 not found on cwp-perf-abc403def" >&2
      exit 1
    fi
    python3 -B - <<'PY'
import base64, gzip, json, os
from pathlib import Path
import sys, tempfile
sys.path.insert(0, "..")
from pipeline.pairs import run_pairs, workloads
with tempfile.TemporaryDirectory() as work:
    root = Path(work)
    doc = Path("../../../areas/rbel/benchmark-graph.rbel.md")
    names = sorted(workloads(doc))
    before, after = root / "before", root / "after"
    for path, elapsed in ((before, 1), (after, 0.5)):
        path.write_text("#!/bin/sh\n" + "".join(f"echo {name} {elapsed}\n" for name in names))
        path.chmod(0o700)
    out = root / "pairs"
    run_pairs(before, after, doc, names, out, group_size=1)
    files = {p.name: p.read_text() for p in out.glob("*.json*")}
if os.environ["RESULT"] == "missing":
    del files["confirm.jsonl"]
data = dict(base=os.environ["SHA"], candidate=os.environ["SHA"], files=files)
print(base64.b64encode(gzip.compress(json.dumps(data).encode())).decode())
PY
    ;;
  delete) ;;
  *) exit 2 ;;
esac
STUB
printf '#!/bin/bash\nexit 0\n' > "$tmp/sleep"
chmod +x "$tmp/gcloud" "$tmp/sleep"
run() {
  RESULT="$1" bash run.sh project subnet "$SHA" "$SHA" "$tmp/$1"
}
if run denied; then exit 1; fi
if grep -q 'instances delete' "$LOG"; then exit 1; fi
if run failure; then exit 1; fi
grep -q 'instances delete' "$LOG"
if run forbidden; then exit 1; fi
if run missing 2> "$tmp/missing.err"; then exit 1; fi
grep -q 'confirm.jsonl' "$tmp/missing.err"
run success > "$tmp/report"
test -f "$LOG.ready"
bash -n "$tmp/success/startup.sh"
test -s "$tmp/success/summary.json"
test "$(grep -c 'instances delete' "$LOG")" -eq 4
grep -q -- '--no-address --no-service-account.*--max-run-duration=60m --instance-termination-action=DELETE' "$LOG"
