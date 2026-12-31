# First conversation lab

[Open the synthetic lab](https://graph-34-41-225-201.sslip.io/first/). The
classic app remains at the origin root. Use synthetic data only. Anonymous
sessions last 15 minutes and depend on the same browser tab and server process.
On HTTPS the passkey claim needs a one-time lab enrollment. A successful
claim preserves the principal. The test transfers a resident credential
between disposable Chromium contexts in memory. It never writes a passkey
to disk. Physical device synchronization remains untested.

## Run from the repository root

Use Rust 1.100, Python 3, Deno 2.9.8 and the cached BFDS dependencies described
in [the browser build](../cwp-browser/README.md). Pin the WLP checkout to
006e232e70ee68c894870c7fd7a4c21a4521dbe8. The build uses a native worker.
Use a fresh target directory when changing the embedded runtime.

```sh
projects/cwp-browser/build.sh
cargo build --locked --manifest-path coworkers/rbel-host/Cargo.toml \
  --config 'profile.dev.package.rbel-host.opt-level=3' --example first
ln -s coworkers/rbel-host/target/debug/examples/first first-worker
deno check projects/first/server.ts projects/first/walk.ts
umask 077
data=$(mktemp -d)
deno run -A projects/first/server.ts "$data" 45131
```

Visit http://localhost:45131/first/ after the worker prints its listening
address. Use localhost for WebAuthn. The default is offline. For Gemini, use the VM-local adapter below and append
`vertex` to the server command. In a second terminal run the following commands.

```sh
proof=$(mktemp -d)
deno run -A projects/first/walk.ts local 1280 "$proof"
deno run -A projects/first/walk.ts local 375 "$proof"
```

## Free-form dogfooding

Send any ordinary text up to 2,048 UTF-8 bytes. The two Acme prompts in
the browser walk are examples. To exercise recall, tell the coworker a
made-up project name, ask for it without repeating it, then ask a third
question. The deployed guest walk passed all three steps on Dec 31 UTC.

A graph can use 12 guest calls or 100 after enrollment in a rolling day.
Guest calls count toward the signed-in allowance. The shared cap is 500.
Wait for a reply before sending another turn. Admission allows one active
request per graph and two overall. Failed generations consume an allowance.
The model sees up to four recent answered turns in the same conversation,
bounded to 4 KiB of history. This context expires after an idle hour or
service restart. The conversation journal remains separate.

The lab uses Gemini 3.1 Flash-Lite
on Google Vertex AI. The lab runs [first-vertex.service](../inference/first-vertex.service)
as firstvertex on graph-parent. The app remains loopback-only. Its private
adapter listens on 127.0.0.1:11438 and authenticates through the VM's
first-lab-vertex identity. The service account can request predictions
and use project services. Only the adapter enforces the model and spending
limits. Keep untrusted workloads off this VM. No Mac session, SSH tunnel,
provider fallback or BEL settlement is involved.

Keep the private ledger at /srv/graph-lab/vertex/calls.sqlite owned by
firstvertex with directory mode 0700 and file mode 0600. Each attempt
permanently reserves $0.40 from the $100 lab budget. Do not reset this
ledger or resume an older copy after a restore without reconciling holds.
Check /ready for HTTP 204 locally, then test the actual provider through
chat. The service logs setup and provider durations without message text.

Run `deno run -A projects/first/freeform.ts https://graph-34-41-225-201.sslip.io/first/ vertex`
to verify the disclosure, free-form replies and recall with synthetic data.
To withdraw inference set `MODE=offline` in /run/first-lab-mode.
For a persistent change also update /etc/tmpfiles.d/first-lab.conf.
A restart ends provisional sessions. Preserve the journal and ledger.

## Recover the VM-local adapter

Mount the original graph disk and verify the ledger before enabling inference.
Restore the firstvertex system user with no login shell and install
`projects/inference/vertex_bridge.py` at `/opt/first-lab/vertex_bridge.py`.
Install `projects/inference/first-vertex.service` in `/etc/systemd/system/`.
Restore `/etc/systemd/system/first-lab.service.d/vertex.conf` as follows.

```ini
[Unit]
Wants=first-vertex.service
After=first-vertex.service
[Service]
Environment=MODE=vertex
```

Restore `/etc/tmpfiles.d/first-lab.conf` with the following line. This
recreates the admission switch after boot. An existing offline switch
is preserved when running tmpfiles manually.

```text
f /run/first-lab-mode 0644 root root - MODE=vertex
```

On the VM, after checking the ledger and identity, run these commands.

```sh
sudo systemd-tmpfiles --create /etc/tmpfiles.d/first-lab.conf
sudo systemctl daemon-reload
sudo systemctl enable --now first-vertex
curl -fsS -o /dev/null -w '%{http_code}\n' http://127.0.0.1:11438/ready
sudo systemctl restart first-lab
sudo journalctl -u first-lab -u first-vertex -b -n 20
```

Wait for the listener on 45131 before testing HTTPS. The first render can
take close to a minute on this VM. Check the public conversation and
provider receipts after startup. Service status alone cannot verify generation.

## Data and rollback

The isolated account firstlab owns /srv/graph-lab/first. The controller
DB maps credentials to principals. A principal selects one journal by its
digest. Only the trusted RBel entrypoint opens visitor and coworker
sessions. It runs before the journal append. The host publishes a new
authorized view after SQLite commits and schedules the response separately.
On a failed append the worker is discarded. On a cold open it reconstructs
CWR by applying the ordered commands, without replaying inference. Preserve
the pack version with the journal. This lab uses an application command log
with a 320-event limit per graph. An interrupted inference is marked
unavailable at restart. There is no general migration or retry service.

Run operator commands only on graph-parent in workloop-graph-lab-v2,
us-central1-a via IAP. The separate unit and cache, loopback port 45131,
cookie and session binding leave the classic app in place. stage.sh and
route.sh prepare are first-install steps only. To withdraw the route,
run these commands on the VM.

```sh
cd /opt/first-lab/current
sudo bash projects/first/route.sh off
sudo systemctl stop first-lab
systemctl is-active graph-lab
```

To restore service, start first-lab, wait for its loopback listener, then
run `sudo bash projects/first/route.sh on`. The script checks the classic
release and exact nginx config before a graceful reload. Leave both
data directories intact. To return to the prior compatible lab release
while withdrawn, repoint only /opt/first-lab/current to
/opt/first-lab/d00435b2. Neither command targets the classic release.

For Gemini dogfooding, the unit requires MODE=vertex in
/run/first-lab-mode at startup and during admission.  The origin and controller DB must be unchanged. The lab walker
reads one synthetic enrollment from stdin. Pipe the private output of
`issue("/srv/graph-lab/first")` from projects/graph-lab/issue.ts over IAP
directly into `deno run -A projects/first/walk.ts lab 375 "$proof"`.
Never put the enrollment in a URL, argument, report or log.

## Observations on the GCP lab

The original lab owner confirmed the handoff. The existing graph-lab
service stayed active at fixture-09f6. During route rehearsal the served
client matched its SHA-256 digest, withdrawal restored the byte-identical
nginx configuration and the classic root body hash was unchanged.

The following Chromium runs used two isolated synthetic graphs and the
same HTTPS hostname on 2026-12-31 UTC. Times are milliseconds. The first
send timing starts at draft entry and ends at rendered transcript text
outside the textarea. The reply timing has that same start. Resume starts
at Sign in and ends when the Thursday card appears in a fresh context.

| Window | Release | Composer | First send visible | Useful reply | Second send visible | Resume |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| 1280 × 850 | d00435b21f04bb1502f79731922f499a74dadec2 | 1532 | 15887 | 23711 | 4818 | 5879 |
| 375 × 850 | fb3fd7ddd74dea12707ba0d1e573a91f0dfc1c37 | 1186 | 15914 | 24261 | 4322 | 5885 |

Both widths passed guest isolation, immediate composer, Friday card,
Thursday edit in detail and conversation, passkey claim, new-context
recovery of the same principal, one copy of each message, persisted
follow-up after exhaustion and no horizontal overflow. Desktop initially
reported 403 when abort beat explicit release. The second release makes
that cleanup idempotent and shares live i2 subscriptions. The narrow
run logged releases of both conversation and detail. An additional desktop
run stopped after its first send to preserve the remaining model allowance.

Qwen3 1.7B named Acme and Friday, recommended rehearsing with a mock
audience and testing the demo path, and repeated one suggestion. It
returned a five-minute rehearsal plan on the second turn. The adapter
recognizes the explicit objective command deterministically. The browser
shows the completed response after its own commit. It does not stream tokens.

The read-only audit `python3 projects/first/audit.py /srv/graph-lab/first 2`
passed for both walks. Each showed one proven principal mapping to one
graph, conversation 0, user message 2, linked coworker reply, user message
4, linked reply with intent 4, an edit against version 5, then follow-up 8.
Both runs had two separate sponsored and disclosed receipts with 58 and
99 generated tokens. Commit times bracketed provider activity. The third
receipt was exhausted with no disclosure, provider or tokens.

The main UX gap is cold write latency. The composer appears quickly but
the first message takes about 16 seconds to appear. A single worker
serializes graph operations. This is a bounded synthetic lab deployment.
