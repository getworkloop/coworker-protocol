# Metal renewal walkthrough

Open the [CEO dashboard](http://127.0.0.1:19262) and
[second CEO session](http://127.0.0.1:19263) together. Both are Usman Gul,
with distinct CWR sessions on one disposable graph. [Scout](http://127.0.0.1:19264)
can inspect this fixture but cannot decide. Anyone on this machine can open
any demo session. Use synthetic data only.

1. In the second session expand **Customer Success → Acme renewal**.
   The offer is blocked. Five requests are pending, one per team.
2. In the first session open **Approve 15% off Acme’s renewal**. Type
   “Maya, review before sending.” Open **Review account health → Check product usage**
   and then **Consult Maya Patel**. Close the review. The direction stays in the input.
3. Choose **Approve**, **Decline** or **Request changes** once. Watch the second
   session. The inbox falls to four, Customer Success falls to zero, and
   the request moves to History. The work changes from blocked to queued
   to prepared. Expand the receipt and compare it with Recent activity.
   Reload to read the same committed outcome.
4. Restart the server or use a fresh port to try another outcome. A browser
   reload keeps the graph. Stopping the process discards it.

Approval drafts **$102,000/year for two years** for Maya to review.
Acme has not accepted. Decline keeps the 10% limit at $108,000/year.
Changes routes the proposal to Scout and Maya for revision. No external
message, CRM write or offer leaves this demo.

## Run from the repository root

Tested on Apple Silicon with Node 26.12.0, Python 3, Rust 1.100.0 and the
local Deno npm cache. Put Rust with its standard library on PATH. The
launcher also recognizes the tested Nix Rust store path. Point WLP at
a clean copy of Workloop revision `006e232e70ee68c894870c7fd7a4c21a4521dbe8`.
The builder reads BFDS from that checkout. For a cold cache the pinned
packages are listed below. Chromium is needed only for verification.

```sh
deno cache npm:react@19.2.8 npm:react-dom@19.2.8 npm:scheduler@0.27.0 npm:@esbuild/darwin-arm64@0.25.12 npm:playwright-core@1.60.0
node "$HOME/Library/Caches/deno/npm/registry.npmjs.org/playwright-core/1.60.0/cli.js" install chromium
```

```sh
export WLP="$HOME/code/getworkloop/wlp-mono"
bash projects/metal/web/build.sh
projects/metal/run.sh
```

Wait for all three addresses. Cold startup includes a Rust build.
Use Ctrl-C to stop. `PORT=19300 projects/metal/run.sh` starts a separate
graph on 19300–19302. The worktree owns the cache under `tmp/coworker-protocol`
and web assets under `tmp/local-views`. To run the unrelated example with
the same build, run `projects/metal/run.sh tasks` and visit
[Lee’s project](http://127.0.0.1:19268). Choose sam and assign the release.

## Reproduce the checks

```sh
projects/metal/verify.sh
node projects/metal/check-graph.mjs
export PATH="/nix/store/7140hfasdvg5w7r26004bcdjpjbsybnw-rust-minimal-1.100.0/bin:$PATH"
RBEL_BUILD_MODE=planner XDG_CACHE_HOME="$PWD/tmp" coworkers/bin/rbel test --dir areas/cwp/memos task-views compiled-view-composition compiled-view-errors
```

The browser suite starts fresh processes on 19276–78, 19280–82,
19284–86 and 19288–92. It uses independent Chromium contexts, asserts
the same JavaScript SHA-256 across packs, and refreshes local evidence under `projects/metal/evidence/`.
The direct test bypasses HTTP and submits a stale decision to CWR.
On any rejection the RBel driver asserts identical graph state, and the
test compares all three deliveries. The existing three view checks passed.

## Integration boundary

The five input files copied from the sibling BFDS prototype matched
`53e7a8fdecf645c8ba5f642856ded3f0c8d182cf` byte for byte before adaptation.
The project memo exports match that snapshot. The shared i2 change
accepts a text binding only for a text mutation input.
The [HTML reference](https://drive.google.com/file/d/1K8QPKYrUF9u6_N4G3sYH6aQdbTJ5UqQT/view?usp=drivesdk)
supplied the story and seed facts.

[The pack](pack.rbel.md) publishes the schema, creates five requests,
compiles i2 selections, subscribes each actor, and lowers authorized
snapshots to display controls. CWR commits the actor's guarded decision.
Scout reads the committed queue through another i2 query and issues
a separate guarded mutation. The Node bridge publishes each completed
snapshot over SSE. It serializes writes, rejects old view versions and
uses a fixed session per loopback listener. The browser retains only
disclosure, input and UI state.

This slice has a single immutable proposal with fixed revision allocations.
The other four requests are informational. Team details and nested transcripts
are bounded snapshots on the request, delivered eagerly. History, activity
and the work tree project the same committed request fields. There is no
independent conversation store, arbitrary-depth navigation, durable restart,
external worker, retry queue or production authentication. The worker runs
synchronously after a decision even if the browser disconnects. The broader
Summit, messaging and rehearsal stories remain outside this walkthrough.

## Opt-in reader integration

Run from the repository root on a trusted Unix machine. The default CLI
delivers synchronously. Set `RBEL_SNAPSHOT_WORKERS=3` for serialized
workers and add `RBEL_SNAPSHOT_SHARED=1` for persistent readers. The
shared mode keeps the complete synthetic graph and history in memory.
Use one disposable process per graph.

```sh
mkdir -p tmp
coworkers/rbel-bootstrap/build.sh tmp/integrated --no-pgo
export METAL_RBEL="$PWD/tmp/integrated"
python3 projects/metal/check-readers.py
python3 projects/metal/check-parity.py
RBEL_SNAPSHOT_WORKERS=3 RBEL_SNAPSHOT_SHARED=1 projects/metal/verify.sh
```

The reader check uses copies under `tmp/reader-check` to inject a
delayed read, a failure and a 60-second timeout. It checks cancellation,
queue saturation, fallback and authorization before and after delivery.
The parity check compares nine page payloads per mode, sorted by session
within each commit. Trace logs stay under `tmp/`. The direct graph check
runs serially so it can examine the full response to every rejected action.
