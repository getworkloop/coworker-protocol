# Package one TeamWorkloop graph

Run the existing [chat host](../../../projects/teamworkloop/chat.rbel.md)
on x86_64 Linux. This slice uses the default two-person room on loopback.
It enables read-only status and leaves the assistant, management actions,
viewer and remote access disabled. Use disposable data only.

## Build and verify

Use a separate build host with modern Nix, Python 3.10+ and rootless
Podman. Run from a checkout containing the packaging commit. Export the
pinned tree so local files cannot enter the build. Keep the output links
until you finish testing.

```sh
set -eu
rev=ded8edd31714cbe69bf8ac58dc027d23af3c920f
build=$(mktemp -d)
git archive "$rev" > "$build/source.tar"
tar -xf "$build/source.tar" -C "$build"
cd "$build"
infra=areas/cwr/infrastructure
nix-build "$infra" -A package -o native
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
mounts private state at /state, runs with the caller's UID and uses a
read-only root with temporary /tmp. No port publishing is needed.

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
podman run -d --name twl-demo --network=host --userns=keep-id \
  --read-only --tmpfs=/tmp -v "$state:/state" "$image" 18142
podman logs twl-demo
podman exec twl-demo /bin/teamworkloop /state status
podman restart twl-demo
podman logs twl-demo
podman stop twl-demo
podman rm twl-demo
```

## Startup inventory

- [Nix](default.nix) reads the repository flake.lock for nixpkgs. Rust,
  Cargo, a C toolchain and Python build rbel-log with its Cargo.lock,
  bundled SQLite, rbel-host and the bootstrap sources. The Rust host
  embeds RBel, CWP and CWR documents. The build selects source files
  independently of any graph-server checkout.
- [Assembly](assemble.sh) executes [the service](service.rbel.md) in
  rbel-log with an in-memory database. Its ordered arguments become
  host.args in the native package. The OCI image contains that same
  package. Nix builds layers and Skopeo converts the local archive to OCI.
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

## Evidence from relief, 29 December 2026

Both Nix derivations evaluated against the locked nixpkgs in a temporary
store. The filtered Rust sources passed the Python bootstrap generation
step. The assembly script ran on the Nix-selected runtime files using
the installed rbel-log, Deno 2.9.10 and system OpenSSL. The native smoke
test passed both stages with an empty inherited environment, fresh Deno
cache and cached-only imports. An invalid port argument exited 64.

No suitable development VM was listed. The relief host had no container
engine or installed Nix builder. The release Rust build, native Nix closure,
OCI conversion, load and container test remain unverified. Run the build
section on a separate machine before relying on either output.
