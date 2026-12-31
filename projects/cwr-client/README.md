# Plain text Hello World

The TLS site on graph-parent includes /opt/cwr-client/client.nginx. nginx
maps /cwr/ to the loopback HTTP host. Each GET and HEAD calls
`home`, which calls the loaded pack's `application/home`.
Restart cwr-http-dev after installing a changed document or pack.
The dev unit opts in to [Server-Timing](../rbel-http/README.md#dev-timing).
Remove `--server-timing` and reload and restart the unit to turn it off.

## Stage on the existing VM

From this branch at the repository root, use a fresh private directory.
The build uses Cargo and the usual RBel image builder (Python at build time).
The service needs only the native binary and three RBel documents.

```sh
vm() {
  gcloud compute ssh graph-parent --project=workloop-graph-lab-v2 \
    --zone=us-central1-a --tunnel-through-iap --command="$1"
}
stage=$(vm 'mktemp -d /tmp/rbel-http.XXXXXXXX')
git archive HEAD coworkers/rbel-bootstrap coworkers/rbel-host areas/rbel areas/cwp areas/cwr \
  projects/cwp-launch/examples/document-edit/trace.rbel.md projects/rbel-http projects/cwr-client |
  vm "cd $stage && tar xf -"
vm "cd $stage/projects/rbel-http && ~/.cargo/bin/cargo build --locked --release && bash tests/http.sh"
```

Run the remaining blocks on the VM from the staged projects/cwr-client
directory. For the initial migration, confirm port 18763 is free and
the installed pack matches. Leave the existing native service running.

```sh
set -e
root=/opt/cwr-client
cmp hello/pack.rbel.md "$root/hello/pack.rbel.md"
sudo install -d "$root/server-dev/hello"
sudo install ../rbel-http/target/release/rbel-http "$root/server-dev/"
sudo install -m644 ../rbel-http/http-server.rbel.md "$root/server-dev/"
sudo install -m644 server.rbel.md "$root/server-dev/"
sudo install -m644 hello/pack.rbel.md "$root/server-dev/hello/"
sudo install -m644 cwr-http-dev.service /etc/systemd/system/
sudo systemctl daemon-reload
sudo systemctl enable --now cwr-http-dev.service
sleep 1
bash check.sh http://127.0.0.1:18763/ --server-timing
```

## Switch and verify

Keep the original include, previous binary and documents and inactive units for rollback.
Use the rollback block if any check fails. Run the public check from
outside the VM as well. Check that four completions share one PID.

```sh
sudo cp -n "$root/client.nginx" "$root/client.nginx.before-server-dev"
sudo install -m644 client.nginx "$root/client.nginx"
sudo nginx -t && sudo systemctl reload nginx
sleep 1
bash check.sh https://graph-34-41-225-201.sslip.io/cwr/ --server-timing
sudo journalctl -u cwr-http-dev -n 12 --no-pager
sudo systemctl disable --now cwr-http.service
bash check.sh https://graph-34-41-225-201.sslip.io/cwr/ --server-timing
```

## Roll back

```sh
root=/opt/cwr-client
sudo systemctl enable --now cwr-http.service
sudo cp "$root/client.nginx.before-server-dev" "$root/client.nginx"
sudo nginx -t && sudo systemctl reload nginx
sleep 1
bash check.sh https://graph-34-41-225-201.sslip.io/cwr/
sudo systemctl disable --now cwr-http-dev.service
```
