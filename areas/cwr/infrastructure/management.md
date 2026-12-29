# Run the disposable Graph Server

Use a dedicated private x86_64 Ubuntu guest with Nix, Python and rootless
Podman. Use only synthetic data. Every administrator of this guest can
read every graph. Keep it free of real accounts and workplace credentials.
No worker, external tools or assistant is required.

From a trusted checkout, set REV to the full reviewed commit ID. Transfer
only the archive to the disposable guest with the team dev-vm tool.

```sh
git archive --format=tar.gz "$REV" > deploy.tar.gz
/workspace/dev-vm upload "$VM" deploy.tar.gz
```

On the guest, run in a fresh directory containing deploy.tar.gz. The two
management tests temporarily bind the private endpoint and remove their
own disposable graphs. They need exclusive use of 18400 and the loopback
range starting at 24100. Choose the assigned private IPv4 address on the
IAP network. The example assumes a single interface.

```sh
set -eu
umask 077
mkdir src
tar xzf deploy.tar.gz -C src
i=src/areas/cwr/infrastructure
ip=$(hostname -I | awk '{print $1}')
nix-build "$i" -A package -o native
nix-build "$i" -A image -o graph.tar
image=$(podman pull -q "oci-archive:$PWD/graph.tar")
python3 "$i/management.py" ./native/bin/teamworkloop "$ip"
python3 "$i/management.py" "podman:$image" "$ip"
```

The [protocol check](management.py) sends Desktop v2 frames directly
to the VM's private IP. It checks the laptop address in each invitation,
TLS, catalog, organization resources, private delivery, independent stop
and restart, and history after management restart. It does not exercise
IAP or a graphical Desktop session.

## Start a fresh operator instance

Run from the same build directory. Keep the output links. The service
runs under the unprivileged guest user. The launcher clears inherited
environment variables. Create the manager directory before first start.
The host checks ownership and mode. For a later start reuse the state
directory and policy. Skip directory and policy creation.

```sh
state=/var/lib/cloudify-management
sudo -n install -d -o "$(id -un)" -g "$(id -gn)" -m 700 "$state"
mkdir -m 700 "$state/manager"
cat >"$state/manager/grants.json" <<'JSON'
{"randall":["@graph_server--create--graph","@graph_server--list--graphs","@graph_server--start--graph","@graph_server--stop--graph"],"dan":["@graph_server--list--graphs"]}
JSON
sudo -n systemd-run --unit=cloudify --uid="$(id -un)" -p KillMode=control-group -p UMask=0077 \
  "$PWD/native/bin/teamworkloop" "$state" --manage --private "$ip"
```

Inspect status, private journal and listeners. Use systemd to restart all
processes together. This transient unit disappears on reboot. Run the
launch command again after a VM start. Only the router should listen on
the private interface. Management and each child must stay on loopback.
Use the routed Management.workloopgraph file for this launch. The basic
desktop-invite helper produces a direct connection without a route.

```sh
native/bin/teamworkloop "$state" status
sudo -n journalctl -u cloudify -n 20
ss -ltn
sudo -n systemctl restart cloudify
```

## Open Desktop

From your laptop with authorized OS Login, sudo and IAP SSH access,
set VM to the guest name. Redirect directly to a new local private file.
Never run the invitation read through dev-vm exec, which records output.
If SSH access is unavailable, have an authorized operator deliver the
file privately. Do not put it in a shared workspace or transcript.

```sh
umask 077
private=$(mktemp -d)
gcloud compute ssh "$VM" --project=workloop-dev --zone=us-central1-a \
  --tunnel-through-iap --command='sudo -n cat /var/lib/cloudify-management/manager/Management.workloopgraph' \
  >"$private/Management.workloopgraph" &&
  test -s "$private/Management.workloopgraph" && echo "$private"
gcloud compute start-iap-tunnel "$VM" 18400 --project=workloop-dev \
  --zone=us-central1-a --local-host-port=127.0.0.1:18401
```

Keep the tunnel open. Use the [routing client](https://github.com/getworkloop/wlp-mono/pull/1953)
to connect to Management.workloopgraph. Select @graph_server as sole
recipient and send `create Playground`, then `list`. Open the private
file indicated in the reply. Each graph authenticates independently.
Use a Desktop build with RBel invitation support. Management and child
files use the data-only RBel object format from projects/teamworkloop/wire.ts.
The canonical fields are host, port, optional route, cert and token. Private
room credentials keep their original storage format.

For an existing TCP passthrough endpoint, launch with
`--manage --private PRIVATE_IP --advertise HOST PORT`. Only the advertised
address changes. The listener remains private. Distribute the original
private files securely. Anyone holding one can authenticate as its owner.

## Stop and recover

Close Desktop, stop the tunnel with Ctrl-C and remove private laptop
copies after the exercise. Before backup, stop writes and follow the
[offline procedure](../graph-server/README.md). Preserve management
identity, grants and the entire private state tree for a full restart.
A child restore needs an empty registry and the original owner principal.
A single child backup cannot recreate the management graph. Never start
the source and a restored copy together.

Stop the unit with `sudo -n systemctl stop cloudify`. Once the guest
owner confirms the exercise is over, use `/workspace/dev-vm delete "$VM"`
from the shared graph. The 12-hour auto-stop leaves a billable disk.
