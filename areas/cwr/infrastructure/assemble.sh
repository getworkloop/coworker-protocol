# Run from the filtered source root. All inputs are supplied by the builder.
set -eu
infra=areas/cwr/infrastructure
root=$out/share/teamworkloop
app=$root/projects/teamworkloop
mkdir -p "$out/bin" "$app" "$root/areas/cwr/adapters" "$root/projects/rbel-log/target/debug"
cp projects/teamworkloop/*.{ts,rbel.md} "$app/"
cp areas/cwr/adapters/graph-terminal.rbel.md "$root/areas/cwr/adapters/"
cp "$streams" "$app/text_line_stream.ts"
sed -i 's|jsr:@std/streams@1/text-line-stream|./text_line_stream.ts|' "$app/customer_setup.ts"
ln -s "$log" "$root/projects/rbel-log/target/debug/rbel-log"
"$log" :memory: "$infra/service.rbel.md" > "$root/host.args"
test -s "$root/host.args"
sed -e "s|@shell@|$shell|" -e "s|@path@|$runtimePath|" -e "s|@root@|$root|" \
  "$infra/launcher" > "$out/bin/teamworkloop"
chmod +x "$out/bin/teamworkloop"
