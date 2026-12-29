# Package the CWR chat host

For the routed multi-graph service, see [Run Graph Server](management.md).

Run the existing [chat host](../../../projects/teamworkloop/chat.rbel.md)
on x86_64 Linux. The two-person room listens on loopback by default.
It enables read-only status and leaves the assistant, management actions,
and viewer disabled. Use disposable data only.

The [launcher](launcher) runs Deno with full permissions and a clean
environment. Use a dedicated unprivileged account, a private state
directory per graph and a writable temporary directory.

## Share one conversation on loopback

Use a disposable, operator-owned state directory. The local launcher
supports the two human author names in the launch-v2 store. Register
each independently with a distinct free port. Keep both processes running.

```sh
state=$(mktemp -d)
app=$PWD/native/bin/teamworkloop
"$app" "$state" --register randall 24301
"$app" "$state" --register dan 24302
"$app" "$state" --account randall &
"$app" "$state" --account dan &
```

Use Connect Graph in separate Desktop profiles. Give each profile only
its own `$state/<name>/Personal.workloopgraph`. Keep the registry, room
directories and every connection file private. The operator can read
both accounts. Only use synthetic local data.

1. In Randall's existing branch, select `@graph_server` and send
   `share dan`. The private reply identifies a project.
2. In Dan's personal graph, select `@graph_server` and send
   `invitations`, then `accept cwp://<project UUID>`. Open the file
   from the private reply with Connect Graph. Dan can read the shared
   history and post text. The server omits parent links, file access,
   private source IDs and room commands.
3. In the original branch, Randall sends `revoke dan` to
   `@graph_server`. This also withdraws a pending invitation. A fresh
   share creates a new project. Already delivered text can have been copied.

Restart with the same two `--account` commands. Preserve the entire state
directory. [The registry](../../../projects/teamworkloop/projects.ts)
stores the account credentials, project UUID, conversation bookmark,
guest, accepted bearer token, revocation and retry records in
`accounts.sqlite`. Each personal host admits its registered owner and
accepted project connections. The store's bootstrap room files do not
authenticate in this mode.

Run the cross-repository test from the Desktop checkout with an absolute
path to the packaged launcher. The test registers its own accounts, opens
two private graphs and a project over TLS and removes its state afterward.

```sh
cd apps/workloop-desktop
deno run -A test_project_sharing.ts /absolute/path/to/native/bin/teamworkloop
```

## Change the service or package

- Edit [service.rbel.md](service.rbel.md) to change storage, startup,
  health checks or ports. It generates the [launcher manifest](service.generated.json).
- Edit [package.rbel.md](package.rbel.md) to change build inputs, files
  shipped with the host, pinned dependencies or the OCI image. It uses
  the [Nix encoder](../../rbel/stdlib/nix.rbel.md) to generate [default.nix](default.nix).

From the repository root, with Python 3 and `rbel` on your `PATH`, regenerate
all registered outputs and check them. Commit each changed output with
its source.

```sh
bin/codegen
bin/codegen --check
git diff -- areas/cwr/infrastructure
```

## Build and verify

The [verification workflow](../../../.github/workflows/teamworkloop.yml)
runs [verify.sh](verify.sh) on relevant PRs using a disposable Linux
runner. It tests both artifacts on loopback and then assigns a temporary
private address to the runner's loopback device to test the private
listener. It checks the Desktop copy without uploading any room files.
Actual IAP routing and Desktop login require a separate guest and laptop.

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
