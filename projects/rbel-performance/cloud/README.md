# Google Cloud graph measurement pilot

For an interactive RBel lab worker, follow the [dev VM runbook](dev-vm.md).
It sets up Rust and LLVM on a private Debian VM with a four-hour lifetime.
The pilot below runs a graph comparison unattended and deletes its VM on exit.

Compare two trusted public commits on one fresh VM. The [graph workload](../../../areas/rbel/benchmark-graph.rbel.md) checks the actor, graph identity, checkpoint, version and inbox data before reporting seconds per call for authorization and a resource read. These are prepared graph operations. Startup, graph construction and AI response time are outside the timer.

## First run

Use Bash, Python 3.10 or later and an authenticated gcloud CLI. Choose a private subnet in us-central1 with outbound access to Ubuntu, GitHub and Nix downloads. The operator needs permission to create, inspect and delete the instance and its boot disk, use that subnet, set metadata and read guest attributes. Run only reviewed revisions since the VM executes both builds. The guest has no service account or public IP. It reports through guest attributes. The operator retries missing guest attributes until timeout and tolerates two consecutive transient errors. Permission errors stop collection. The operator requests deletion on exit and Compute Engine has a 60 minute deletion deadline.

From the repository root, compare main to itself first.

```sh
mkdir -p tmp
sha=$(git rev-parse origin/main)
bash projects/rbel-performance/cloud/run.sh "$PROJECT" "$SUBNET" "$sha" "$sha" tmp/cloud-control-1
```

Repeat in a new output directory on a fresh VM. Inspect the medians and noise for each case. A confirmed speedup between identical revisions means the environment needs investigation. Keep these controls with the first candidate run. Replace the second SHA with the full candidate commit to measure a change.

## Reading a run

The pilot fixes a c3-standard-4 in us-central1-a, a dated Ubuntu 24.04 x86 image and logical CPU 2. Both builds use the base revision's Nix PGO shell with matching flake inputs. The baseline supplies the workload and pairing code. Start a new series if the profile, workload or compiler changes.

Both cases are primary. The [paired runner](../pipeline/pairs.py) takes five alternating identical-binary pairs, then five screening pairs. Each pair uses one fresh process per arm. Each case must beat its noise-adjusted floor (at least 2%) and win four pairs. Confirmation swaps binary locations and requires eight wins in ten fresh pairs plus the same floor.

A successful command means the measurements were collected. Check `summary.json` for the performance outcome. Preserve the whole directory including raw pairs, thresholds, input hashes, revisions, compiler, VM details and startup script. Keep the raw directory private. VM details can identify the project. Share only reviewed summaries and sanitized evidence. Keep failed runs separate. Check the named VM and disk after an interrupted run.

This profile still needs cloud controls and a live cleanup check before it can replace the [reference procedure](../experiment-protocol.md). The two graph cases alone cannot certify a release.

Run `bash projects/rbel-performance/cloud/test.sh` to exercise collection and cleanup offline.
