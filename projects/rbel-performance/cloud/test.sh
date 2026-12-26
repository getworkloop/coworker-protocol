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
    python3 - <<'PY'
import base64, gzip, json, os
files = {name: "{}" for name in ("inputs.json", "thresholds.json", "noise.jsonl", "screen.jsonl", "summary.json")}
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
run success
bash -n "$tmp/success/startup.sh"
test -s "$tmp/success/summary.json"
test "$(grep -c 'instances delete' "$LOG")" -eq 2
grep -q -- '--no-address --no-service-account.*--max-run-duration=60m --instance-termination-action=DELETE' "$LOG"
