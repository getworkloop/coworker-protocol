let
  root = ../../..;
  lock = (builtins.fromJSON (builtins.readFile (root + "/flake.lock"))).nodes.nixpkgs.locked;
  pkgs = import (builtins.fetchTarball {
    url = "https://codeload.github.com/NixOS/nixpkgs/tar.gz/${lock.rev}";
    sha256 = lock.narHash;
  }) { system = "x86_64-linux"; config = {}; overlays = []; };
  fs = pkgs.lib.fileset;
  source = files: fs.toSource { inherit root; fileset = fs.unions files; };
  named = dir: names: map (name: root + "/${dir}/${name}") names;
  docs = dir: names: named dir (map (name: "${name}.rbel.md") names);
  rust = dir: fs.fileFilter (file: file.hasExt "rs") (root + "/${dir}");
  log = pkgs.rustPlatform.buildRustPackage {
    pname = "rbel-log";
    version = "0.1.0";
    src = source ([
      (rust "coworkers/rbel-bootstrap")
      (rust "coworkers/rbel-host")
      (rust "projects/rbel-log/src")
      ../../../coworkers/rbel-bootstrap/compile_bel.py
      ../../../coworkers/rbel-host/Cargo.toml
      ../../../projects/rbel-log/Cargo.toml
      ../../../projects/rbel-log/Cargo.lock
      ../../../projects/cwp-launch/examples/document-edit/trace.rbel.md
      (fs.fileFilter (f: f.hasExt "bel" || f.name == "default-names.txt") ../../rbel)
    ] ++ docs "areas/rbel" [
      "bel" "rbel" "cli" "repl" "repl-reader" "repl-start" "scratch" "subprocess"
      "stdlib" "stdlib/record" "stdlib/json-aliases" "stdlib/json/json"
      "stdlib/json/schema" "stdlib/toml" "stdlib/yaml" "compact-integer-comparison"
      "exact-arithmetic" "large-integers"
    ] ++ docs "areas/cwp" [ "cwp" "declarations" "grants" "pack-composition" ]
      ++ docs "areas/cwr" [
        "runtime" "builtin" "discovery" "adapters/software"
        "adapters/graph-terminal" "adapters/graph-log"
      ] ++ docs "projects/rbel-log" [ "log" "runner" ]);
    cargoRoot = "projects/rbel-log";
    buildAndTestSubdir = "projects/rbel-log";
    cargoLock.lockFile = ../../../projects/rbel-log/Cargo.lock;
    nativeBuildInputs = [ pkgs.python3 ];
    doCheck = false;
  };
  app = "projects/teamworkloop";
  runtime = source ([
    ./launcher ./assemble.sh ./service.rbel.md ../adapters/graph-terminal.rbel.md
  ] ++ docs app [
    "chat" "common" "coordination-input" "worker" "cwr" "pack" "assistant" "directory" "intent"
  ] ++ named app (map (name: "${name}.ts") [
    "io" "intent" "customer_setup" "wire" "existing_graph" "hosted_refs" "uuid_refs"
    "graph_ref" "worker_transport" "action_refs" "codex_checkpoint" "attachments"
    "latency" "graph_base" "room_host" "graph_protocol" "slow_store" "activity"
    "resume" "restart" "status"
  ]));
  package = pkgs.runCommand "teamworkloop" {
    inherit runtime;
    log = "${log}/bin/rbel-log";
    streams = pkgs.fetchurl {
      url = "https://jsr.io/@std/streams/1.2.0/text_line_stream.ts";
      sha256 = "e2c277bfd3f5b5a9506711f11cf3d0850fd3e84bd3c3f5acbe6c807674f205e1";
    };
    shell = pkgs.runtimeShell;
    runtimePath = pkgs.lib.makeBinPath [ pkgs.deno pkgs.openssl pkgs.coreutils ];
  } ''
    cd "$runtime"
    bash areas/cwr/infrastructure/assemble.sh
  '';
  layers = pkgs.dockerTools.buildLayeredImage {
    name = "teamworkloop";
    tag = "local";
    contents = [ package ];
    config = {
      Entrypoint = [ "/bin/teamworkloop" "/state" ];
      User = "10001:10001";
    };
  };
  image = pkgs.runCommand "teamworkloop.oci.tar" { nativeBuildInputs = [ pkgs.skopeo ]; } ''
    skopeo --insecure-policy copy docker-archive:${layers} oci-archive:$out:teamworkloop
  '';
in { inherit package image; }
