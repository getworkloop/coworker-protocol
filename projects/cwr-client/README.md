# Plain text Hello World

The TLS site on graph-parent includes /opt/cwr-client/client.nginx. nginx
maps /cwr/ to the loopback HTTP host. Each GET and HEAD calls
`server/handle`, which calls the loaded pack's `application/home`.
Restart cwr-native after installing a changed document or pack.

## Stage on the existing VM

From this branch at the repository root, use a fresh private directory.
The build uses Cargo and the usual RBel image builder (Python at build time).
The service needs only the native binary and two RBel documents.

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
directory. For the initial migration, confirm port 18761 is free and
the installed pack matches. Leave the existing adapter running.

```sh
set -e
root=/opt/cwr-client
cmp hello/pack.rbel.md "$root/hello/pack.rbel.md"
sudo install -d "$root/native/hello"
sudo install ../rbel-http/target/release/rbel-http "$root/native/"
sudo install -m644 server.rbel.md "$root/native/"
sudo install -m644 hello/pack.rbel.md "$root/native/hello/"
sudo install -m644 cwr-native.service /etc/systemd/system/
sudo systemctl daemon-reload
sudo systemctl enable --now cwr-native.service
sleep 1
bash check.sh http://127.0.0.1:18761/
```

## Switch and verify

Keep the original include, adapter files and inactive units for rollback.
Use the rollback block if any check fails. Run the public check from
outside the VM as well. Check that four completions share one PID.

```sh
sudo cp -n "$root/client.nginx" "$root/client.nginx.before-native"
sudo install -m644 client.nginx "$root/client.nginx"
sudo nginx -t && sudo systemctl reload nginx
bash check.sh https://graph-34-41-225-201.sslip.io/cwr/
sudo journalctl -u cwr-native -n 12 --no-pager
sudo systemctl disable --now cwr-client.socket
sudo systemctl stop cwr-client.service
bash check.sh https://graph-34-41-225-201.sslip.io/cwr/
```

## Roll back

```sh
root=/opt/cwr-client
sudo systemctl enable --now cwr-client.socket
sudo cp "$root/client.nginx.before-native" "$root/client.nginx"
sudo nginx -t && sudo systemctl reload nginx
bash check.sh https://graph-34-41-225-201.sslip.io/cwr/
sudo systemctl disable --now cwr-native.service
```
