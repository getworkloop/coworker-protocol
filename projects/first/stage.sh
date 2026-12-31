#!/bin/bash
set -euo pipefail
test "$(hostname -s)" = graph-parent
test "$(readlink -f /opt/graph-lab/current)" = /opt/graph-lab/fixture-09f6
systemctl is-active graph-lab
mountpoint -q /srv/graph-lab
[[ $1 =~ ^[a-f0-9]{8,40}$ ]]
root=/opt/first-lab
test ! -e "$root/$1"
if ! id firstlab >/dev/null 2>&1; then
  useradd -r -U -d /nonexistent -s /usr/sbin/nologin firstlab
fi
install -d -m700 -o firstlab -g firstlab /srv/graph-lab/first /var/cache/first-lab
install -d -m755 "$root/$1"
cp -R areas projects tmp first-worker "$root/$1"
install -D -m644 resources/packs/bfds/pack.rbel.md "$root/$1/resources/packs/bfds/pack.rbel.md"
chown -R root:root "$root/$1"
chmod -R u=rwX,go=rX "$root/$1"
cp -R cache/. /var/cache/first-lab/
chown -R firstlab:firstlab /var/cache/first-lab
test ! -e "$root/current"
ln -s "$root/$1" "$root/current"
install -m644 projects/first/first-lab.service /etc/systemd/system/
systemctl daemon-reload
systemctl start first-lab
