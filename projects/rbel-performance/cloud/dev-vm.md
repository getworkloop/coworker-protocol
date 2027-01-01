# Start a private RBel development VM

Use this runbook for one interactive performance experiment. It creates a
billable Debian 12 worker with 8 vCPUs, 32 GiB of memory and a 30 GB balanced
boot disk. Compute Engine deletes the VM and disk after **four hours**.
Closing SSH leaves the worker running. Save results before the deadline.

The worker uses OS Login and SSH through Identity-Aware Proxy (IAP). It has
no external IP or attached service account. Use public source and disposable
fixtures. Keep credentials and private data off the worker.

## 1. Check access and choose the control

Run the local commands in one Bash session from the repository root. Use an
account with permission to manage dev instances and disks, set instance
metadata, use the private subnet and connect through IAP and OS Login.
The subnet needs outbound access for Debian packages, Rust, GitHub and Cargo.
If `gcloud` is missing, a Nix shell can provide it with
`nix shell nixpkgs#google-cloud-sdk --command bash`.

```bash
project=workloop-dev
zone=us-central1-a
subnet=graph-dev-central
cloud=projects/rbel-performance/cloud
target=(--project="$project" --zone="$zone")
gcloud auth list --filter=status:ACTIVE
gcloud compute instances list --project="$project" --filter='labels.purpose=rbel-dev'
git fetch --no-tags https://github.com/getworkloop/coworker-protocol.git refs/heads/main &&
  rev=$(git rev-parse --verify 'FETCH_HEAD^{commit}') &&
  git log -1 --format='%H %s' "$rev"
```

Stop if a command fails. If Google requests fresh authentication, run
`gcloud auth login` locally and repeat the access check. Confirm the revision
before creating a VM. To reproduce the January 1, 2027 setup, set
`rev=d83a71379d0fa94fe95e409e33307381246cb42e` instead.

## 2. Create and verify one worker

Compute Engine runs the [startup script](dev-vm-startup.sh) as root on the
guest. Keep the printed name and numeric ID for cleanup. If creation is
interrupted, describe the same name before retrying.

```bash
run=$(date -u +%Y%m%d-%H%M%S)
vm=rbel-dev-$run
printf 'Worker %s in %s/%s\n' "$vm" "$project" "$zone"
vm_id=$(gcloud compute instances create "$vm" "${target[@]}" \
  --machine-type=n2-standard-8 --subnet="$subnet" \
  --no-address --no-service-account --no-scopes \
  --image-project=debian-cloud --image-family=debian-12 \
  --boot-disk-size=30GB --boot-disk-type=pd-balanced --boot-disk-auto-delete \
  --max-run-duration=4h --instance-termination-action=DELETE --no-restart-on-failure \
  --labels="purpose=rbel-dev,expiry=4h,run=$run" --metadata=enable-oslogin=TRUE \
  --metadata-from-file="startup-script=$cloud/dev-vm-startup.sh" \
  --quiet --format='value(id)')
printf 'Instance ID %s\n' "$vm_id"
```

```bash
gcloud compute instances describe "$vm" "${target[@]}" \
  --format='json(name,id,status,zone,machineType,lastStartTimestamp,labels,scheduling,serviceAccounts,networkInterfaces[].subnetwork,networkInterfaces[].accessConfigs,disks[].source,disks[].boot,disks[].autoDelete,disks[].diskSizeGb)'
```

Match the ID and run label. Check for `RUNNING`, `n2-standard-8`, the selected
subnet, empty or absent `accessConfigs` and `serviceAccounts`, and one 30 GB
boot disk named after the VM with `autoDelete` true. Check
`scheduling.maxRunDuration.seconds` is `14400` and
`instanceTerminationAction` is `DELETE`. Record the deadline as
`lastStartTimestamp` plus four hours, keeping its time zone offset.

## 3. Prepare the checkout and connect

From the same local shell, send the [preparation script](dev-vm-prepare.sh)
over SSH. It waits up to three minutes for Rust and LLVM, then fetches the
public commit directly from GitHub into `~/rbel-dev/control`.

```bash
ssh_worker=(gcloud compute ssh "$vm" "${target[@]}" --tunnel-through-iap --quiet)
"${ssh_worker[@]}" --command="bash -s -- $rev" < "$cloud/dev-vm-prepare.sh"
```

Look for Rust and Cargo 1.95.0, an LLVM version, a passing Rust smoke test,
three offline Cargo checks, the RBel compiler output hash and
`Worker ready at` followed by the chosen commit. The worker is ready for
builds. Preparation runs no benchmark. Rerunning it leaves a modified control
or a checkout at a different commit untouched.

For the January 1 revision `d83a7137`, the worker generated this SHA-256 for
`~/rbel-dev/compiled.rs`. Other commits can produce a different hash.

```text
d6426d349a176b501f0d3d713f6fc50be2e6f2dac244db8d2dc0e47069df875c
```

If SSH is still starting, retry the preparation command on the same VM.
For a timeout or setup failure, inspect the guest log from the local shell.
`rbel-ready` marks Rust installation. `pgo-ready` marks LLVM readiness.

```bash
"${ssh_worker[@]}" --command='tail -n 40 /var/log/rbel-setup.log'
```

Open an interactive session from the local shell.

```bash
"${ssh_worker[@]}"
```

In the **guest shell**, load the toolchain and check the machine. Keep the
control clean and work in a sibling directory.

```bash
source /etc/profile.d/rbel.sh
cd ~/rbel-dev/control
git log -1 --oneline
nproc
free -h
df -h .
```

Follow the [experiment protocol](../experiment-protocol.md) for measurements.
Save evidence in `~/rbel-dev/results` and allow time to export it. Use
`exit` to return to the local shell.

## 4. Export results and retire the worker

If you collected results, copy them to a fresh private local directory.
Verify the files and any checksums before deleting the worker.

```bash
out=$(mktemp -d "$HOME/$vm-results.XXXXXX")
gcloud compute scp "${target[@]}" --tunnel-through-iap --recurse \
  "${vm}:rbel-dev/results" "$out/" &&
printf 'Local results in %s/results\n' "$out"
```

To finish early, compare the live ID with the one recorded at creation and
confirm deletion only for this worker. If it has already expired, skip to
the inventory checks.

```bash
live_id=$(gcloud compute instances describe "$vm" "${target[@]}" --format='value(id)')
if [[ -n $vm_id && $live_id == "$vm_id" ]]; then
  gcloud compute instances delete "$vm" "${target[@]}"
else
  echo "Missing or mismatched instance ID. Skipping deletion." >&2
fi
```

Both commands should succeed with no matching rows. Investigate any remaining
disk by name, zone and ownership before taking further action.

```bash
gcloud compute instances list --project="$project" --filter="name=$vm"
gcloud compute disks list --project="$project" --filter="name=$vm"
```
