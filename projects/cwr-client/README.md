# Hello World and the Metal CEO prototype

The dev VM serves Hello World at / and Metal CEO at /proto. The prototype
pack reads the original HTML through its document-local resource binding on
every GET and HEAD. Keep Metal-CEO.html outside Git. Its interactive script
is part of the supplied file. The host uses no adapter.

The demo declares `(http/server/use http/server/timing)` before both routes.
Remove that line and restart the service to disable all timing. The demo
aliases RBel's `function` as `lambda` in its own namespace. The prototype
measurement includes the pack call and file read. It sits inside handler,
which sits inside dispatch. See [measurement boundaries](../rbel-http/README.md#dev-timing).

## Stage on graph-parent

Use IAP in project workloop-graph-lab-v2, zone us-central1-a. From a clean
checkout or git archive on the VM, start in projects/rbel-http. Keep
cwr-proto running on 18764 and confirm 18765 is available.
Check the [HTTP build prerequisites](../rbel-http/README.md#release-builds).
For a release without profile-guided optimization, use
`./build.sh --no-pgo` in place of `./build.sh` below. Both builds
put the executable in the same place.

```sh
set -e
root=/opt/cwr-client
asset="$root/server-proto/Metal-CEO.html"
echo "07657dc6974028a817875625b6296eb90211d0bf52007c1b3b27fcd21a1d32fc  $asset" | sha256sum -c -
./build.sh
bash tests/http.sh
bash tests/compare.sh "$asset"
cd ../cwr-client
```

Install the staged service and check the loopback routes before switching.

```sh
dest="$root/server-middleware"
sudo install -d "$dest/hello" "$dest/prototype"
sudo install ../rbel-http/target/bin/rbel-http "$dest/"
sudo install -m644 ../rbel-http/http-server.rbel.md server.rbel.md "$asset" "$dest/"
sudo install -m644 hello/pack.rbel.md "$dest/hello/"
sudo install -m644 prototype/pack.rbel.md "$dest/prototype/"
sudo install -m644 cwr-proto-middleware.service /etc/systemd/system/
sudo systemctl daemon-reload
sudo systemctl enable --now cwr-proto-middleware
sleep 1
bash check-proto.sh http://127.0.0.1:18765
```

## Switch and verify

```sh
sudo cp -n "$root/client.nginx" "$root/client.before-middleware.nginx"
sudo install -m644 client.nginx "$root/client.nginx"
sudo nginx -t && sudo systemctl reload nginx
sleep 1
bash check-proto.sh https://graph-34-41-225-201.sslip.io
```

Repeat the public check externally. Confirm the root has five timing
fields and /proto adds prototype in Chrome DevTools under Network → Timing.
After verification, run `sudo systemctl disable --now cwr-proto`.

## Roll back

```sh
root=/opt/cwr-client
sudo systemctl enable --now cwr-proto
sleep 1
bash check.sh http://127.0.0.1:18764/
curl -fsS http://127.0.0.1:18764/proto | cmp - "$root/server-proto/Metal-CEO.html"
sudo cp "$root/client.before-middleware.nginx" "$root/client.nginx"
sudo nginx -t && sudo systemctl reload nginx
sleep 1
bash check.sh https://graph-34-41-225-201.sslip.io/
curl -fsS https://graph-34-41-225-201.sslip.io/proto | cmp - "$root/server-proto/Metal-CEO.html"
sudo systemctl disable --now cwr-proto-middleware
```
