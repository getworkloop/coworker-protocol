# Generated from package.rbel.md. Regenerate with bin/codegen.
let
  buildFiles = [ "areas/cwr/adapters/graph-terminal.rbel.md" "coworkers/rbel-bootstrap/compile_bel.py" "coworkers/rbel-host/Cargo.toml" "projects/rbel-log/Cargo.toml" "projects/rbel-log/Cargo.lock" "projects/cwp-launch/examples/document-edit/trace.rbel.md" "areas/rbel/bel.rbel.md" "areas/rbel/rbel.rbel.md" "areas/rbel/cli.rbel.md" "areas/rbel/repl.rbel.md" "areas/rbel/repl-reader.rbel.md" "areas/rbel/repl-start.rbel.md" "areas/rbel/scratch.rbel.md" "areas/rbel/subprocess.rbel.md" "areas/rbel/stdlib.rbel.md" "areas/rbel/stdlib/record.rbel.md" "areas/rbel/stdlib/json-aliases.rbel.md" "areas/rbel/stdlib/json/json.rbel.md" "areas/rbel/stdlib/json/schema.rbel.md" "areas/rbel/stdlib/toml.rbel.md" "areas/rbel/stdlib/yaml.rbel.md" "areas/rbel/compact-integer-comparison.rbel.md" "areas/rbel/exact-arithmetic.rbel.md" "areas/rbel/large-integers.rbel.md" "areas/cwp/cwp.rbel.md" "areas/cwp/declarations.rbel.md" "areas/cwp/grants.rbel.md" "areas/cwp/pack-composition.rbel.md" "areas/cwp/compile-entity.rbel.md" "areas/cwp/entity.rbel.md" "areas/cwp/entity-expressions.rbel.md" "areas/cwp/entity-policy.rbel.md" "areas/cwp/entities/grant.rbel.md" "areas/cwr/runtime.rbel.md" "areas/cwr/legacy-conversations.rbel.md" "areas/cwr/builtin.rbel.md" "areas/cwr/discovery.rbel.md" "areas/cwr/adapters/software.rbel.md" "areas/cwr/entity-index.rbel.md" "areas/cwr/entity-query.rbel.md" "areas/cwr/entity-policy.rbel.md" "areas/cwr/entity-count.rbel.md" "areas/cwr/entity-expressions.rbel.md" "areas/cwr/adapters/graph-log.rbel.md" "projects/rbel-log/log.rbel.md" "projects/rbel-log/runner.rbel.md" ];
  runtimeFiles = [ "areas/cwr/adapters/graph-terminal.rbel.md" "areas/rbel/turns.rbel.md" "areas/cwr/runtime.rbel.md" "areas/cwr/legacy-conversations.rbel.md" "areas/cwr/graph-server/pack.rbel.md" "areas/cwr/graph-server/organization.rbel.md" "areas/cwr/graph-server/server.ts" "areas/cwr/graph-server/views.ts" "areas/cwr/graph-server/chat.ts" "areas/cwr/graph-server/route.ts" "areas/cwr/graph-server/organizations.ts" "areas/cwr/graph-server/recovery.ts" "areas/cwr/graph-server/import_launch.ts" "areas/cwr/graph-server/import_launch_cli.ts" "projects/teamworkloop/chat.rbel.md" "projects/teamworkloop/common.rbel.md" "projects/teamworkloop/coordination-input.rbel.md" "projects/teamworkloop/worker.rbel.md" "projects/teamworkloop/cwr.rbel.md" "projects/teamworkloop/pack.rbel.md" "projects/teamworkloop/assistant.rbel.md" "projects/teamworkloop/directory.rbel.md" "projects/teamworkloop/intent.rbel.md" "projects/teamworkloop/budget.rbel.md" "projects/teamworkloop/title-budget.rbel.md" "areas/rbel/integrations/typescript/mod.ts" "areas/rbel/integrations/typescript/sandbox.ts" "areas/rbel/integrations/typescript/sandbox_worker.ts" "projects/teamworkloop/graph_manager.ts" "projects/teamworkloop/io.ts" "projects/teamworkloop/title_budget.ts" "projects/teamworkloop/connection_metrics.ts" "projects/teamworkloop/intent.ts" "projects/teamworkloop/customer_setup.ts" "projects/teamworkloop/wire.ts" "projects/teamworkloop/existing_graph.ts" "projects/teamworkloop/hosted_refs.ts" "projects/teamworkloop/uuid_refs.ts" "projects/teamworkloop/projects.ts" "projects/teamworkloop/graph_ref.ts" "projects/teamworkloop/worker_transport.ts" "projects/teamworkloop/action_refs.ts" "projects/teamworkloop/codex_checkpoint.ts" "projects/teamworkloop/attachments.ts" "projects/teamworkloop/latency.ts" "projects/teamworkloop/graph_base.ts" "projects/teamworkloop/room_host.ts" "projects/teamworkloop/graph_protocol.ts" "projects/teamworkloop/slow_store.ts" "projects/teamworkloop/activity.ts" "projects/teamworkloop/resume.ts" "projects/teamworkloop/restart.ts" "projects/teamworkloop/status.ts" ];
in # Build the native package and image.
let
  root = ../../..;
  lock = (builtins.fromJSON (builtins.readFile (root + "/flake.lock"))).nodes.nixpkgs.locked;
  pkgs = import (builtins.fetchTarball {
    url = "https://codeload.github.com/NixOS/nixpkgs/tar.gz/${lock.rev}";
    sha256 = lock.narHash;
  }) {
    system = "x86_64-linux";
    config = {};
    overlays = [];
  };
  binary = "rbel-log";
  cargoRoot = "projects/rbel-log";
  rustSources = [ "coworkers/rbel-bootstrap" "coworkers/rbel-host" "projects/rbel-log/src" ];
  fs = pkgs.lib.fileset;
  path = name: root + "/${name}";
  source = files: fs.toSource {
    inherit root;
    fileset = fs.unions files;
  };
  rust = dir: fs.fileFilter (file: file.hasExt "rs") (path dir);
  name = "teamworkloop";
  binaryPath = "projects/rbel-log/target/debug/rbel-log";
  importers = [ "projects/teamworkloop/customer_setup.ts" "projects/teamworkloop/graph_manager.ts" "areas/cwr/graph-server/server.ts" ];
  module = "jsr:@std/streams@1/text-line-stream";
  moduleFile = "text_line_stream.ts";
  service = builtins.fromJSON (builtins.readFile ./service.generated.json);
  log = pkgs.rustPlatform.buildRustPackage {
    pname = binary;
    version = "0.1.0";
    src = source (map path buildFiles ++ map rust rustSources ++ [ (fs.fileFilter (f: f.hasExt "bel" || f.name == "default-names.txt") (path "areas/rbel")) ]);
    inherit cargoRoot;
    buildAndTestSubdir = cargoRoot;
    cargoLock.lockFile = path "${cargoRoot}/Cargo.lock";
    nativeBuildInputs = [ pkgs.python3 pkgs.pkg-config ];
    buildInputs = [ pkgs.sqlite ];
    doCheck = false;
  };
  package = pkgs.runCommand name {
    runtime = source (map path runtimeFiles);
    log = "${log}/bin/${binary}";
    vendor = pkgs.fetchurl {
      url = "https://jsr.io/@std/streams/1.2.0/text_line_stream.ts";
      sha256 = "e2c277bfd3f5b5a9506711f11cf3d0850fd3e84bd3c3f5acbe6c807674f205e1";
    };
    runtimePath = pkgs.lib.makeBinPath [ pkgs.deno pkgs.openssl pkgs.coreutils ];
  } ''
    "$log" :memory: ${./service.rbel.md} > service.generated.json
    diff -u ${./service.generated.json} service.generated.json
    root=$out/share/${name}
    mkdir -p "$out/bin" "$root/$(dirname ${binaryPath})"
    cp -r "$runtime"/. "$root/"
    chmod -R u+w "$root"
    cp service.generated.json "$root/"
    cp ${./start.ts} "$root/start.ts"
    for importer in ${pkgs.lib.escapeShellArgs importers}; do
      cp --no-clobber "$vendor" "$root/$(dirname "$importer")/${moduleFile}"
      substituteInPlace "$root/$importer" \
        --replace-fail '${module}' './${moduleFile}'
    done
    ln -s "$log" "$root/${binaryPath}"
    substitute ${./launcher} "$out/bin/${name}" \
      --replace-fail '@shell@' '${pkgs.runtimeShell}' --replace-fail '@path@' "$runtimePath" \
      --replace-fail '@root@' "$root" --replace-fail '@health@' '${service.health}' \
      --replace-fail '@room@' '${service.room}' --replace-fail '@cache@' '${service.cache}'
    chmod +x "$out/bin/${name}"
  '';
  layers = pkgs.dockerTools.buildLayeredImage {
    inherit name;
    tag = "local";
    contents = [ package ];
    config = {
      Entrypoint = [ "/bin/${name}" "/state" ];
      User = "10001:10001";
    };
  };
  image = pkgs.runCommand "${name}.oci.tar" {
    nativeBuildInputs = [ pkgs.skopeo ];
  } ''
    skopeo --insecure-policy --tmpdir="$TMPDIR" copy docker-archive:${layers} oci-archive:$out:${name}
  '';
in {
  inherit package image;
  inherit (pkgs) deno;
}
