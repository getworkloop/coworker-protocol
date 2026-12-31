#!/bin/bash
set -euo pipefail
test "$(hostname -s)" = graph-parent
test "$(readlink -f /opt/graph-lab/current)" = /opt/graph-lab/fixture-09f6
systemctl is-active graph-lab
file=/etc/nginx/sites-enabled/graph
base=/opt/first-lab/graph.before
next=/opt/first-lab/graph.after
case "${1:-}" in
  prepare)
    test ! -e "$base"
    cp -p "$file" "$base"
    python3 - "$base" "$next" <<'PY'
import pathlib,sys
src=pathlib.Path(sys.argv[1]).read_text()
start=src.rindex(" location / {")
end=src.index("\n }",start)+3
slot=src[start:end]
assert '/first/' not in src and slot.count('127.0.0.1:35231;')==1
new=slot.replace('location / {','location ^~ /first/ {\n   client_max_body_size 32k;').replace('127.0.0.1:35231;', '127.0.0.1:45131;')
pathlib.Path(sys.argv[2]).write_text(src[:start]+new+'\n'+src[start:])
PY
    exit 0;;
  on)
    curl -fsS -H 'Host: graph-34-41-225-201.sslip.io' http://127.0.0.1:45131/first/ >/dev/null
    from=$base; to=$next;;
  off) from=$next; to=$base;;
  *) exit 2;;
esac
cmp "$file" "$from"
cp "$to" "$file"
if ! nginx -t || ! systemctl reload nginx; then
  cp "$from" "$file"
  nginx -t && systemctl reload nginx
  exit 1
fi
systemctl is-active graph-lab
