# Package one TeamWorkloop graph

For the routed multi-graph service, see [Run Graph Server](management.md).

Run the existing [chat host](../../../projects/teamworkloop/chat.rbel.md)
on x86_64 Linux. The two-person room listens on loopback by default.
It enables read-only status and leaves the assistant, management actions,
and viewer disabled. Use disposable data only.

## Build and verify

Use a separate build host with modern Nix, Python 3.10+ and rootless
Podman. Run from a checkout containing the packaging commit. Export the
pinned tree so local files cannot enter the build. Keep the output links
until you finish testing.

```sh
set -eu
rev=$(git rev-parse HEAD)
echo "$rev"
build=$(mktemp -d)
git archive "$rev" > "$build/source.tar"
tar -xf "$build/source.tar" -C "$build"
cd "$build"
infra=areas/cwr/infrastructure
nix-build "$infra" -A package -o native
nix-build "$infra" -A deno -o deno
./deno/bin/deno test --no-config --no-lock --cached-only "$infra/start_test.ts"
python3 "$infra/smoke.py" ./native/bin/teamworkloop
nix-build "$infra" -A image -o teamworkloop.oci.tar
tar -tf teamworkloop.oci.tar | grep -E 'oci-layout|index.json'
image=$(podman pull -q "oci-archive:$PWD/teamworkloop.oci.tar")
python3 "$infra/smoke.py" "podman:$image"
```

Each test starts a fresh host on a kernel-assigned port, checks status,
joins over TLS, posts a message, stops the host and starts a second
instance. It verifies the graph pin and reads the message with the original
invitation. Expect two PASS lines per target. Temporary rooms are removed.
Podman uses the Linux host network so the test can reach loopback. It
mounts private state at /state and uses a read-only root with temporary
/tmp. Explicitly select the caller's UID and GID in the keep-id mapping
so the image user can access the 0700 bind mount. No port publishing is needed.

## Operate a disposable instance

From the build directory, choose an unused port. Save the state path.
Keep it short enough for the room's Unix sockets (103 bytes including
/room/status.sock). Keep logs private.

```sh
umask 077
state=$(mktemp -d)
echo "$state"
./native/bin/teamworkloop "$state" 18142 >"$state/host.log" 2>&1 &
pid=$!
tail -f "$state/host.log"
```

After the listening line, interrupt tail. Check for running status, stop,
then repeat the launch with the same directory. Never run both copies.

```sh
./native/bin/teamworkloop "$state" status
kill -TERM "$pid"
wait "$pid" || true
```

For the container use a **fresh** private directory. After startup, run
the status and log commands. Restart with the same mount.

```sh
state=$(mktemp -d)
podman run -d --name twl-demo --network=host --userns=keep-id --user "$(id -u):$(id -g)" \
  --read-only --tmpfs=/tmp -v "$state:/state" "$image" 18142
podman logs twl-demo
podman exec twl-demo /bin/teamworkloop /state status
podman restart twl-demo
podman logs twl-demo
podman stop twl-demo
podman rm twl-demo
```

## Desktop through IAP

The default is 127.0.0.1 port 8142, with an optional numeric port. To
use [the private VM tunnel](https://github.com/getworkloop/wlp-mono/pull/1945),
choose an assigned RFC 1918 IPv4 address on a disposable guest. This
exposes TCP 18400 to **anyone who can reach that interface**. Keep
firewall access restricted to IAP. The launcher rejects unassigned,
public and wildcard addresses. Supplying a port alone stays on loopback.

On the guest, start a fresh room. Replace the example address. Wait
for the listening line in the private log before exporting an invitation.

```sh
umask 077
state=$(mktemp -d)
./native/bin/teamworkloop "$state" --private 10.10.0.5 >"$state/host.log" 2>&1 &
pid=$!
tail -f "$state/host.log"
# After interrupting tail
./native/bin/teamworkloop "$state" status
./native/bin/teamworkloop "$state" desktop-invite randall
```

For Podman append `--private 10.10.0.5` after the image in the host-network
example. Run `podman exec twl-demo /bin/teamworkloop /state desktop-invite randall`.
The copy in `$state/randall.desktop.invite` is created once with mode 0600.
It preserves the original token and certificate, leaves the original
room file untouched and sets the **laptop** endpoint to 127.0.0.1 port 18401.
Give each member only their own copy through a private channel. Making a
copy does not rotate access. Other guest administrators can read guest files.

On the laptop, use an authorized account and replace dev-example. Leave
this command running while opening the copy in Desktop. Port 18400 on
the laptop stays free for relief.

```sh
gcloud compute start-iap-tunnel dev-example 18400 --project=workloop-dev \
  --zone=us-central1-a --local-host-port=127.0.0.1:18401
```

Stop the tunnel after use. The tunnel grants transport access only.
The graph still checks invitations.

## Change the service

Edit [service.rbel.md](service.rbel.md) from a trusted checkout. The
checked-in JSON lets Nix select dependencies before the Rust host exists.
From the repository root regenerate it with a previously built interpreter.

```sh
infra=areas/cwr/infrastructure
log=projects/rbel-log/target/debug/rbel-log
"$log" :memory: "$infra/service.rbel.md" > "$infra/service.json"
```

The package rebuilds the manifest and fails on any difference. The
[verification workflow](../../../.github/workflows/teamworkloop.yml)
runs [verify.sh](verify.sh) on relevant PRs using a disposable Linux
runner. It tests both artifacts on loopback and then assigns a temporary
private address to the runner's loopback device to test the private
listener. It checks the Desktop copy without uploading any room files.
Actual IAP routing and Desktop login require a separate guest and laptop.

## Startup inventory

- [Nix](default.nix) reads the repository flake.lock for nixpkgs. Rust,
  Cargo, a C toolchain and Python build rbel-log with its Cargo.lock,
  Nixpkgs SQLite, rbel-host and the bootstrap sources. The Rust host
  embeds RBel, CWP and CWR documents. The build selects source files
  independently of any graph-server checkout.
- Nix consumes the generated record to select inputs, install files and
  set the container entrypoint. [start.ts](start.ts) uses that same record
  for the host arguments and endpoints. Status uses the declared probe
  and [smoke.py](smoke.py) checks its expected state. Skopeo converts the
  local image archive to OCI.
- [The launcher](launcher) starts Deno with a clean environment and
  full permissions. Use a dedicated unprivileged account. Deno 2.9+
  supplies TLS, Node compatibility and SQLite. The single JSR import
  from customer_setup.ts is replaced with a hash-pinned local copy of
  @std/streams 1.2.0 text_line_stream.ts. No runtime download is needed.
- [io.ts](../../../projects/teamworkloop/io.ts) starts chat.rbel.md
  with an in-memory interpreter. [common.rbel.md](../../../projects/teamworkloop/common.rbel.md)
  starts a second rbel-log with --project for the durable store. Both
  look under projects/rbel-log/target/debug, where the package links
  the release binary. OpenSSL generates the first TLS certificate and
  key. The layer contains no initialized room.
- Allocate one private writable state directory per graph, a writable
  temporary directory and a free TCP port (default 8142). The launcher
  uses the state directory as HOME and puts Deno's cache under deno/.

## What must survive replacement

Preserve the complete private room directory offline, including SQLite
and its sidecars, uuid-graph, any graph-base, host.key, host.pem,
individual invitations, configuration and recovery markers. The default
launch.sqlite contains history, grants, identity mappings and attachment
data. Other rosters select different databases. The stock certificate
lasts 30 days. Invitations contain bearer credentials. Never publish them
or add state to a checkout, image or Nix input. Protect any interrupted
room.setup-* directory too.

Locks, status sockets, active connections, resume windows and Deno cache
are transient. Keep one writer. A local lock cannot protect copies on
different hosts. For managed graphs, also preserve workspace and private
registration together and protect worker home and credentials separately.
Assistant mode would require the worker adapter, Codex executable, account
home and workspace configuration. See the [offline procedure](../../../projects/teamworkloop/graph_manager.md)
before considering other graphs. This test covers restart on one host only.
