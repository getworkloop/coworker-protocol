# CWR chat host packages

Nix builds the chat host that runs the coworker runtime (CWR) in two
forms. The Linux package runs directly on a host. The container image
wraps that same package and passes a state directory path to its
[launcher](launcher). Both use the [same startup settings](service.rbel.md).

Edit this [RBel](../../rbel/rbel.rbel.md) document to change what Nix
builds. For example, if a startup script imports a new local file, add
it to [`runtime-files`](#which-files-does-the-host-read-at-runtime).
If the interpreter embeds a new document, add it to
[`build-files`](#what-rebuilds-the-interpreter). Only the second change
requires recompiling the interpreter.

[Regenerate](README.md#change-the-service-or-package) and commit
[default.nix](default.nix) with the source change. Keeping the generated
build instructions in the repository lets Nix build the interpreter
from a clean checkout before anyone runs RBel.

## Where do the build tools come from?

The repository’s [flake.lock](../../../flake.lock) selects a revision
of Nixpkgs, the collection that supplies the compiler, Deno and the image
builder. Changing that revision can change all three. Nix checks the
download against the hash in the lockfile and selects tools for
`x86_64-linux`.

The generator needs Nix to look up the revision when it builds the
package. The [Nix encoder](../../rbel/stdlib/nix.rbel.md) quotes ordinary
strings like `"x86_64-linux"`. Wrapping `lock.narHash` in `nix/trusted`
instead tells the encoder to emit an expression that reads the hash.
`with-attributes` combines a Nix function such as `builtins.fetchTarball`
with named arguments such as `url` and `sha256`.

```rbel code
(set encoder (require "~@/areas/rbel/stdlib/nix.rbel.md"))

(define-function with-attributes (callee fields)
  (nix/trusted (append callee " " (nix/encode (nix/attrs fields)))))

(set archive
  (with-attributes "builtins.fetchTarball"
    (list
      (nix/binding "url"
        (nix/trusted "\"https://codeload.github.com/NixOS/nixpkgs/tar.gz/${lock.rev}\""))
      (nix/binding "sha256" (nix/trusted "lock.narHash")))))

(set tools
  (list
    (nix/binding "root" (nix/trusted "../../.."))
    (nix/binding "lock"
      (nix/trusted "(builtins.fromJSON (builtins.readFile (root + \"/flake.lock\"))).nodes.nixpkgs.locked"))
    (nix/binding "pkgs"
      (with-attributes (append "import (" (nix/encode archive) ")")
        (list (nix/binding "system" "x86_64-linux")
              (nix/binding "config" (nix/attrs nil))
              (nix/binding "overlays" (nix/items nil)))))))
```

## Which files does the host read at runtime?

The host reads [chat.rbel.md](../../../projects/teamworkloop/chat.rbel.md)
from disk. Editing it changes the package without recompiling
`rbel-log`, the RBel interpreter. Nix copies only the paths in
`runtime-files` into the runtime source tree. It doesn’t follow imports,
so a missing file can go unnoticed until the host tries to load it.

The package preserves the repository layout so relative imports still
work. To list files that share a directory and suffix, `paths` takes
both along with a list of names. In the examples, the quote before
each list supplies the names as data. `documents-for` adds the
`.rbel.md` suffix.

```rbel code
(define-function paths (base names suffix)
  (map names (function (name) (append base "/" name suffix))))
(define-function documents-for (base names) (paths base names ".rbel.md"))
```

```rbel example=package-paths
(paths "app" '("io" "status") ".ts")
=> ("app/io.ts" "app/status.ts")

(documents-for "areas/rbel" '("stdlib/json/schema"))
=> ("areas/rbel/stdlib/json/schema.rbel.md")
```

The [graph terminal](../adapters/graph-terminal.rbel.md) belongs to
both `runtime-files` and `build-files`. The chat program loads it by path at startup and
[the interpreter](../../../projects/rbel-log/src/main.rs) embeds it
at build time. Both lists use the path defined here as `terminal`.

```rbel code
(set terminal "areas/cwr/adapters/graph-terminal.rbel.md")
```

For example, `(paths app '("io" "status") ".ts")` gives the paths
to the two scripts named in the [service manifest](service.generated.json).
If either script moves, update both the list here and the path in
[service.rbel.md](service.rbel.md).

```rbel code
(set manager "areas/cwr/graph-server")
(set app "projects/teamworkloop")
(set runtime-files
  (append (list terminal)
    (documents-for "areas/rbel" '("turns"))
    (documents-for "areas/cwr" '("runtime" "legacy-conversations"))
    (documents-for manager '("pack" "organization"))
    (paths manager '("server" "views" "chat" "route" "organizations" "recovery" "import_launch" "import_launch_cli") ".ts")
    (documents-for app '("chat" "common" "coordination-input" "worker" "cwr"
                     "pack" "assistant" "directory" "intent" "budget" "title-budget"))
    (paths "areas/rbel/integrations/typescript" '("mod" "sandbox" "sandbox_worker") ".ts")
    (paths app '("graph_manager" "io" "title_budget" "connection_metrics" "intent" "customer_setup" "wire" "existing_graph" "hosted_refs"
                 "uuid_refs" "projects" "graph_ref" "worker_transport" "action_refs" "codex_checkpoint"
                 "attachments" "latency" "graph_base" "room_host" "graph_protocol" "slow_store"
                 "activity" "resume" "restart" "status") ".ts")))
```

## What rebuilds the interpreter?

Nix rebuilds `rbel-log` when any of its inputs changes. Alongside
the embedded documents, `build-files` includes the Python script that prepares Bel
code for the build and the manifests and lockfile for Cargo, Rust’s
build tool.

```rbel code
(set log-project "projects/rbel-log"
     host-project "coworkers/rbel-host" bootstrap "coworkers/rbel-bootstrap")
(set build-files
  (append
    (list terminal (append bootstrap "/compile_bel.py")
          (append host-project "/Cargo.toml") (append log-project "/Cargo.toml")
          (append log-project "/Cargo.lock")
          "projects/cwp-launch/examples/document-edit/trace.rbel.md")
    (documents-for "areas/rbel"
      '("bel" "rbel" "cli" "repl" "repl-reader" "repl-start" "scratch" "subprocess"
        "stdlib" "stdlib/record" "stdlib/json-aliases" "stdlib/json/json"
        "stdlib/json/schema" "stdlib/toml" "stdlib/yaml" "compact-integer-comparison"
        "exact-arithmetic" "large-integers"))
    (documents-for "areas/cwp" '("cwp" "declarations" "grants" "pack-composition" "compile-entity" "entity" "entity-expressions" "entity-policy" "entities/grant"))
    (documents-for "areas/cwr" '("runtime" "legacy-conversations" "builtin" "discovery" "adapters/software" "entity-index" "entity-query" "entity-policy" "entity-count" "entity-expressions" "adapters/graph-log"))
    (documents-for log-project '("log" "runner"))))
```

Rust source files follow a different rule. Nix automatically includes
every `.rs` file under the directories in `rustSources`. A new Rust file
in `projects/rbel-log/src` needs no entry in `build-files`.

```rbel code
(set binary "rbel-log")
(set sources
  (list
    (nix/binding "binary" binary)
    (nix/binding "cargoRoot" log-project)
    (nix/binding "rustSources"
      (nix/items (list bootstrap host-project (append log-project "/src"))))
    (nix/binding "fs" (nix/trusted "pkgs.lib.fileset"))
    (nix/binding "path" (nix/trusted "name: root + \"/${name}\""))
    (nix/binding "source"
      (with-attributes "files: fs.toSource"
        (list (nix/trusted "inherit root;")
              (nix/binding "fileset" (nix/trusted "fs.unions files")))))
    (nix/binding "rust"
      (nix/trusted "dir: fs.fileFilter (file: file.hasExt \"rs\") (path dir)"))))
```

Nix also collects `.bel` files and `default-names.txt` under
`areas/rbel`. The [Cargo lockfile](../../../projects/rbel-log/Cargo.lock)
fixes the Rust dependency versions. With `doCheck` set to false,
the package build skips Cargo tests.

```rbel code
(set bel-files
  (nix/trusted
    "(fs.fileFilter (f: f.hasExt \"bel\" || f.name == \"default-names.txt\") (path \"areas/rbel\"))"))

(set interpreter
  (with-attributes "pkgs.rustPlatform.buildRustPackage"
    (list
      (nix/binding "pname" (nix/trusted "binary"))
      (nix/binding "version" "0.1.0")
      (nix/binding "src"
        (nix/trusted
          (append "source (map path buildFiles ++ map rust rustSources ++ "
                  (nix/encode (nix/items (list bel-files))) ")")))
      (nix/trusted "inherit cargoRoot;")
      (nix/binding "buildAndTestSubdir" (nix/trusted "cargoRoot"))
      (nix/binding (nix/trusted "cargoLock.lockFile")
        (nix/trusted "path \"${cargoRoot}/Cargo.lock\""))
      (nix/binding "nativeBuildInputs" (nix/trusted "[ pkgs.python3 pkgs.pkg-config ]"))
      (nix/binding "buildInputs" (nix/trusted "[ pkgs.sqlite ]"))
      (nix/binding "doCheck" (nix/trusted "false")))))
```

## Why can the host start without downloading dependencies?

The launcher runs Deno with downloads disabled, even on the first
start with an empty cache. Three scripts import the same streams module
from JSR. Nix fetches one version during the build. The installer
copies it beside each script in `importers` and rewrites each import
to use the local file.

If another script imports that module, include the script in both
`runtime-files` and `importers`. The first list ships the script and
the second tells the installer to rewrite its import. To upgrade the
module, change the `vendor` URL and hash together.

The launcher also puts OpenSSL on the search path so the host can
create a certificate and private key for a new room.

The [chat adapter](../../../projects/teamworkloop/io.ts) and
[room store](../../../projects/teamworkloop/common.rbel.md#find-the-room)
look for `rbel-log` under `target/debug`. The installer links the release
binary there so the same scripts work in a checkout and in the package.

```rbel code
(set settings
  (list
    (nix/binding "name" "teamworkloop")
    (nix/binding "binaryPath" (append log-project "/target/debug/" binary))
    (nix/binding "importers"
      (nix/items (list (append app "/customer_setup.ts")
                       (append app "/graph_manager.ts")
                       (append manager "/server.ts"))))
    (nix/binding "module" "jsr:@std/streams@1/text-line-stream")
    (nix/binding "moduleFile" "text_line_stream.ts")
    (nix/binding "service"
      (nix/trusted "builtins.fromJSON (builtins.readFile ./service.generated.json)"))))

(set runtime
  (list
    (nix/binding "runtime" (nix/trusted "source (map path runtimeFiles)"))
    (nix/binding "log" (nix/trusted "\"${log}/bin/${binary}\""))
    (nix/binding "vendor"
      (with-attributes "pkgs.fetchurl"
        (list (nix/binding "url" "https://jsr.io/@std/streams/1.2.0/text_line_stream.ts")
              (nix/binding "sha256" "e2c277bfd3f5b5a9506711f11cf3d0850fd3e84bd3c3f5acbe6c807674f205e1"))))
    (nix/binding "runtimePath"
      (nix/trusted "pkgs.lib.makeBinPath [ pkgs.deno pkgs.openssl pkgs.coreutils ]"))))
```

The installer runs [service.rbel.md](service.rbel.md) with the newly
built interpreter. If the result differs from the checked-in
[manifest](service.generated.json), the build stops. Otherwise the
installer copies the manifest for [start.ts](start.ts) and fills in
the launcher’s health script, room and cache paths.

```rbel code
(set install
  '("\"$log\" :memory: ${./service.rbel.md} > service.generated.json"
    "diff -u ${./service.generated.json} service.generated.json"
    "root=$out/share/${name}"
    "mkdir -p \"$out/bin\" \"$root/$(dirname ${binaryPath})\""
    "cp -r \"$runtime\"/. \"$root/\""
    "chmod -R u+w \"$root\""
    "cp service.generated.json \"$root/\""
    "cp ${./start.ts} \"$root/start.ts\""
    "for importer in ${pkgs.lib.escapeShellArgs importers}; do"
    "  cp --no-clobber \"$vendor\" \"$root/$(dirname \"$importer\")/${moduleFile}\""
    "  substituteInPlace \"$root/$importer\" \\"
    "    --replace-fail '${module}' './${moduleFile}'"
    "done"
    "ln -s \"$log\" \"$root/${binaryPath}\""
    "substitute ${./launcher} \"$out/bin/${name}\" \\"
    "  --replace-fail '@shell@' '${pkgs.runtimeShell}' --replace-fail '@path@' \"$runtimePath\" \\"
    "  --replace-fail '@root@' \"$root\" --replace-fail '@health@' '${service.health}' \\"
    "  --replace-fail '@room@' '${service.room}' --replace-fail '@cache@' '${service.cache}'"
    "chmod +x \"$out/bin/${name}\""))
```

Nix passes the named inputs to the shell as environment variables
such as `$runtime`. It expands expressions such as `${name}`
before the shell runs. Both the installer and the image converter use
this form of `runCommand`.

```rbel code
(set newline (list \lf))
(define-function run-command (name inputs commands)
  (nix/trusted
    (append "pkgs.runCommand " (nix/encode name) " " (nix/encode (nix/attrs inputs))
            " ''" newline
            (apply append (map commands (function (line) (append "  " line newline))))
            "''")))

(set package (run-command (nix/trusted "name") runtime install))
```

## What does the container add?

The image sets the startup command (`Entrypoint`) to
`/bin/teamworkloop /state` and runs it as user and group `10001:10001`.
The image contains no initialized room. Changing `/state` changes where
the launcher looks for data without moving any files. Changing `User`
can leave the host unable to write to the existing directory. Neither
setting affects the package when run directly.

```rbel code
(set container
  (nix/attrs
    (list
      (nix/binding "Entrypoint"
        (nix/items (list (nix/trusted "\"/bin/${name}\"")
                         "/state")))
      (nix/binding "User" "10001:10001"))))

(set layers
  (with-attributes "pkgs.dockerTools.buildLayeredImage"
    (list (nix/trusted "inherit name;")
          (nix/binding "tag" "local")
          (nix/binding "contents" (nix/items (list (nix/trusted "package"))))
          (nix/binding "config" container))))
```

The layer builder produces a Docker archive. Skopeo converts that local
archive to the Open Container Initiative (OCI) format for import into
Podman. This adds a build step but keeps the converter out of the image.

```rbel code
(set image
  (run-command (nix/trusted "\"${name}.oci.tar\"")
    (list (nix/binding "nativeBuildInputs" (nix/items (list (nix/trusted "pkgs.skopeo")))))
    '("skopeo --insecure-policy --tmpdir=\"$TMPDIR\" copy docker-archive:${layers} oci-archive:$out:${name}")))
```

## Write the Nix file

The [build instructions](README.md#build-and-verify) select `package`
or `image` and use the same version of Deno for the startup tests.

The generator writes the file lists first, then the Nix expressions that
use them. Two writes keep the interpreter from assembling the entire
file as one long list of characters.

```rbel code
(set builds
  (list (nix/binding "log" interpreter)
        (nix/binding "package" package)
        (nix/binding "layers" layers)
        (nix/binding "image" image)))
(set outputs
  (nix/attrs (list (nix/trusted "inherit package image;")
                   (nix/trusted "inherit (pkgs) deno;"))))

(set file-lists
  (list (nix/binding "buildFiles" (nix/items build-files))
        (nix/binding "runtimeFiles" (nix/items runtime-files))))

(set header (rbel/write-text
  (append "# Generated from package.rbel.md. Regenerate with bin/codegen." newline
          (nix/document file-lists (nix/trusted "# Build the native package and image.")))
  rbel/stdout))
(set result (rbel/write-text
  (nix/document (append tools sources settings builds) outputs)
  rbel/stdout))
```
