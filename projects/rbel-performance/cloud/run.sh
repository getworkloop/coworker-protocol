#!/bin/bash
set -euo pipefail
if [[ $# != 5 || ! $3 =~ ^[0-9a-f]{40}$ || ! $4 =~ ^[0-9a-f]{40}$ ]]; then
  echo "Usage: bash run.sh PROJECT PRIVATE_SUBNET BASE_SHA CANDIDATE_SHA NEW_OUTPUT_DIR" >&2
  exit 2
fi
zone=us-central1-a
machine=c3-standard-4
image=ubuntu-2404-noble-amd64-v20261222
vm=cwp-perf-$(python3 -c 'import secrets; print(secrets.token_hex(6))')
mkdir -m 700 -- "$5"
guest=$5/startup.sh
{ echo '#!/bin/bash'; echo "BASE=$3 CANDIDATE=$4"; cat "$(dirname "$0")/guest.sh"; } > "$guest"
instance() {
  gcloud compute instances "$1" "$vm" --project="$project" --zone="$zone" --quiet "${@:2}"
}
project=$1
echo "$vm $zone $machine $image $3 $4" | tee "$5/profile.txt"
instance create --machine-type="$machine" --subnet="$2" --no-address \
  --no-service-account --no-scopes --image-project=ubuntu-os-cloud --image="$image" \
  --boot-disk-type=pd-balanced --boot-disk-size=50GB --boot-disk-auto-delete \
  --max-run-duration=60m --instance-termination-action=DELETE \
  --metadata=block-project-ssh-keys=TRUE,enable-guest-attributes=TRUE \
  --metadata-from-file=startup-script="$guest"
trap 'instance delete' EXIT
instance describe --format='json(id,cpuPlatform,creationTimestamp,machineType,zone)' > "$5/vm.json"
until (( SECONDS >= 3420 )); do
  sleep 20
  instance get-guest-attributes --filter='namespace=cwp AND key=result' --format='value(value)' > "$5/response"
  [[ -s "$5/response" ]] || continue
  if grep -q '^failed-' "$5/response"; then cat "$5/response" >&2; exit 1; fi
  python3 - "$5" "$3" "$4" <<'PY'
import base64, gzip, json, pathlib, sys
out = pathlib.Path(sys.argv[1])
data = json.loads(gzip.decompress(base64.b64decode((out / "response").read_bytes())))
if [data["base"], data["candidate"]] != sys.argv[2:]:
    raise ValueError("Unexpected revisions")
files = data.pop("files")
for name in ("inputs.json", "thresholds.json", "noise.jsonl", "screen.jsonl", "confirm.jsonl", "summary.json"):
    if name != "confirm.jsonl" or name in files:
        (out / name).write_text(files[name])
(out / "environment.json").write_text(json.dumps(data, indent=2))
print(files["summary.json"])
PY
  exit 0
done
echo "Timed out waiting for $vm" >&2
exit 1
