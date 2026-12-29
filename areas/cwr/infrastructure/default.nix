let
  root = ../../..;
  service = builtins.fromJSON (builtins.readFile ./service.json);
  lock = (builtins.fromJSON (builtins.readFile (root + "/flake.lock"))).nodes.nixpkgs.locked;
  pkgs = import (builtins.fetchTarball {
    url = "https://codeload.github.com/NixOS/nixpkgs/tar.gz/${lock.rev}";
    sha256 = lock.narHash;
  }) { inherit (service) system; config = {}; overlays = []; };
  fs = pkgs.lib.fileset;
  path = name: root + "/${name}";
  source = files: fs.toSource { inherit root; fileset = fs.unions files; };
  dependencies = map (name: pkgs.${name});
  rust = dir: fs.fileFilter (file: file.hasExt "rs") (path dir);
  log = pkgs.rustPlatform.buildRustPackage {
    pname = service.binary;
    version = "0.1.0";
    src = source (map path service.buildFiles ++ map rust service.rustSources ++ [
      (fs.fileFilter (f: f.hasExt "bel" || f.name == "default-names.txt") (path service.belSources))
    ]);
    inherit (service) cargoRoot;
    buildAndTestSubdir = service.cargoRoot;
    cargoLock.lockFile = path "${service.cargoRoot}/Cargo.lock";
    nativeBuildInputs = dependencies service.buildInputs;
    buildInputs = dependencies service.libraries;
    doCheck = false;
  };
  package = pkgs.runCommand service.name {
    runtime = source (map path service.runtimeFiles);
    log = "${log}/bin/${service.binary}";
    vendor = pkgs.fetchurl { url = service.moduleURL; sha256 = service.moduleHash; };
    runtimePath = pkgs.lib.makeBinPath (dependencies service.dependencies);
  } ''
    "$log" :memory: ${./service.rbel.md} > service.json
    diff -u ${./service.json} service.json
    root=$out/share/${service.name}
    mkdir -p "$out/bin" "$root/$(dirname ${service.binaryPath})"
    cp -r "$runtime"/. "$root/"
    chmod -R u+w "$root"
    cp service.json "$root/"
    cp ${./start.ts} "$root/start.ts"
    for importer in ${pkgs.lib.escapeShellArgs service.importers}; do
      cp --no-clobber "$vendor" "$root/$(dirname "$importer")/${service.moduleFile}"
      substituteInPlace "$root/$importer" \
        --replace-fail '${service.module}' './${service.moduleFile}'
    done
    ln -s "$log" "$root/${service.binaryPath}"
    substitute ${./launcher} "$out/bin/${service.name}" \
      --replace-fail '@shell@' '${pkgs.runtimeShell}' --replace-fail '@path@' "$runtimePath" \
      --replace-fail '@root@' "$root" --replace-fail '@health@' '${service.health}' \
      --replace-fail '@room@' '${service.room}' --replace-fail '@cache@' '${service.cache}'
    chmod +x "$out/bin/${service.name}"
  '';
  layers = pkgs.dockerTools.buildLayeredImage {
    inherit (service) name;
    tag = "local";
    contents = [ package ];
    config = {
      Entrypoint = [ "/bin/${service.name}" service.stateMount ];
      User = service.user;
    };
  };
  image = pkgs.runCommand "${service.name}.oci.tar" { nativeBuildInputs = [ pkgs.skopeo ]; } ''
    skopeo --insecure-policy --tmpdir="$TMPDIR" copy docker-archive:${layers} oci-archive:$out:${service.name}
  '';
in { inherit package image; inherit (pkgs) deno; }
