# CWR chat host manifest

The [chat host](../../../projects/teamworkloop/chat.rbel.md) runs the coworker runtime (CWR) and makes a graph available to coworkers. People can connect through Workloop, participate in conversations and return later to see what they missed.

The host stores the graph's history and identity separately from the software that runs it. This lets us update the software without replacing the graph.

The host calls the shared space where coworkers join the graph’s
conversations a *room*. The room directory holds the files the host
needs to reopen that graph.

This [RBel](../../rbel/rbel.rbel.md) document generates the
[manifest](service.generated.json) that tells Nix which files to package
and the launcher how to start the host.

## Starting a room

The launcher uses Deno to run [io.ts](../../../projects/teamworkloop/io.ts)
with the arguments `chat host room --status`. The first two arguments
tell the [chat program](../../../projects/teamworkloop/chat.rbel.md)
to host a room. The third, `room`, names the directory to open.
The last, `--status`, lets the launcher check on the host.

### Room data across restarts

The launcher starts the host in `/state`, so the host looks for
`/state/room`. If that directory is missing, the host
[creates it](../../../projects/teamworkloop/chat.rbel.md#host)
and sets up a new graph with its own identity. It also creates a
private key, a certificate and invitations.

The host runs two copies of the RBel interpreter, `rbel-log`. One tracks
connected clients in memory. The other records messages in the graph’s
database. A restart drops the connections. When Workloop reconnects,
the host can replay the messages people missed.

Each graph needs its own private directory mounted at `/state` with
write access for the container’s user and group (`10001:10001`).
Mounting the same directory after a package update preserves the
database, private key, certificate and invitations. Existing links
continue to work because the directory also holds the
[graph’s identity files](../../../projects/teamworkloop/README.md#copy-and-reopen-graph-links).
Deno can rebuild its cache in `/state/deno`.

Changing `(set room "room")` to `(set room "other")` makes the host
open `/state/other` and leaves `/state/room` untouched. Both the storage
settings and the startup arguments use the value of `room`.

Each group of settings is a [record](../../rbel/stdlib/record.rbel.md#create-a-record).
`record/create` takes each key followed by its value and returns a list
of pairs in the same order. In `"room" room`, the quoted string names
the field and the variable supplies the directory name.

```rbel code
(set room "room")
(set storage-fields
  (record/create
    "stateMount" "/state"
    "room" room
    "cache" "deno"
    "user" "10001:10001"))
```

### How the launcher checks the host

With `--status`, the host opens a local Unix socket for read-only
queries. [status.ts](../../../projects/teamworkloop/status.ts) reads
the host’s state through that socket. A health check can tell whether
the host is accepting new work (`running`) without joining the room.

The launcher uses `entry` to start the host and `health` to check it.
Both scripts live in the directory named by `app`. The function
`append` combines that path with each script’s filename.

```rbel code
(set app "projects/teamworkloop")
(set startup-fields
  (record/create
    "entry" (append app "/io.ts")
    "arguments" (list "chat" "host" room "--status")
    "health" (append app "/status.ts")
    "healthy" "running"))
```

### Connecting to the room

The launcher supplies the address and port separately from the startup
arguments. By default the host listens on `127.0.0.1:8142`, so only
clients on the same machine can connect.

To move the listener to `127.0.0.1:8143`, set `port` to `"8143"` in
`network-fields` below, update the [network example](#generating-the-manifest)
and [regenerate the manifest](README.md#change-the-service). The two
ports for remote connections stay the same.

To reach a remote host, Workloop connects to the address in the
invitation, `127.0.0.1:18401` on the laptop. An Identity-Aware Proxy
(IAP) tunnel forwards connections from that port (`desktopPort`) to
port `18400` on the host (`privatePort`). The host must listen on its
private IPv4 address and the firewall must allow only IAP to reach
that port.

```rbel code
(set loopback "127.0.0.1")
(set network-fields
  (record/create
    "loopback" loopback
    "port" "8142"
    "privatePort" "18400"
    "desktopPort" "18401"))
```

## Packaging the host

Nix packages the chat program and its interpreter together. The host
reads [chat.rbel.md](../../../projects/teamworkloop/chat.rbel.md) from
disk at startup, so a new package can include changes to that file
without recompiling `rbel-log`. Changes to documents embedded in
`rbel-log` require recompilation. The manifest lists files the host
loads from disk in `runtime-files` and files the build needs in
`build-files`.

### Files the host loads from disk

The package keeps the repository’s directory layout so that scripts
like `io.ts` can find their imports by relative path. To list a group
of files in one directory, `paths` adds the directory and suffix to
each name in turn. For RBel documents, `documents` supplies the
`.rbel.md` suffix.

```rbel code
(define-function paths (base names suffix)
  (map names (function (name) (append base "/" name suffix))))
(define-function documents (base names) (paths base names ".rbel.md"))
```

```rbel example=service-paths
(paths "app" '("io" "status") ".ts")
=> ("app/io.ts" "app/status.ts")

(documents "areas/rbel" '("stdlib/json/schema"))
=> ("areas/rbel/stdlib/json/schema.rbel.md")
```

The [graph terminal](../adapters/graph-terminal.rbel.md) belongs to
both lists. The chat program loads it by path at startup and
[the interpreter](../../../projects/rbel-log/src/main.rs) embeds it
at build time. Both lists use the path defined here as `terminal`.

```rbel code
(set terminal "areas/cwr/adapters/graph-terminal.rbel.md")
```

Nix copies the files listed in `runtime-files` into the package.
The build doesn’t follow imports, so the list includes the local
files that chat imports directly or indirectly.

```rbel code
(set runtime-files
  (append (list terminal)
    (documents app '("chat" "common" "coordination-input" "worker" "cwr"
                     "pack" "assistant" "directory" "intent"))
    (paths app '("io" "intent" "customer_setup" "wire" "existing_graph" "hosted_refs"
                 "uuid_refs" "graph_ref" "worker_transport" "action_refs" "codex_checkpoint"
                 "attachments" "latency" "graph_base" "room_host" "graph_protocol" "slow_store"
                 "activity" "resume" "restart" "status") ".ts")))
```

### Running Deno offline

The host needs to start without network access even when Deno’s cache
is empty. One import in
[customer_setup.ts](../../../projects/teamworkloop/customer_setup.ts)
would make Deno fetch version 1 of the streams library.

The manifest selects version 1.2.0. At build time, Nix downloads the
file at `moduleURL`, checks its contents against `moduleHash` and
rewrites the import to use the packaged file. To change versions,
update both the URL and the hash.

The package also includes OpenSSL so the host can create the TLS
certificate and private key for a new room.

```rbel code
(set dependency-fields
  (record/create
    "dependencies" '("deno" "openssl" "coreutils")
    "importer" (append app "/customer_setup.ts")
    "module" "jsr:@std/streams@1/text-line-stream"
    "moduleURL" "https://jsr.io/@std/streams/1.2.0/text_line_stream.ts"
    "moduleHash" "e2c277bfd3f5b5a9506711f11cf3d0850fd3e84bd3c3f5acbe6c807674f205e1"
    "moduleFile" "text_line_stream.ts"))
```

### Building and installing the interpreter

Nix collects Rust sources from the directories in `rustSources` and Bel
sources and default names from `belSources`. The build also needs a few
specific files. `build-files` lists the bootstrap script, Cargo manifests
and lockfile, and the documents the interpreter embeds.

```rbel code
(set log-project "projects/rbel-log"
     host-project "coworkers/rbel-host" bootstrap "coworkers/rbel-bootstrap")
(set build-files
  (append
    (list terminal (append bootstrap "/compile_bel.py")
          (append host-project "/Cargo.toml") (append log-project "/Cargo.toml")
          (append log-project "/Cargo.lock")
          "projects/cwp-launch/examples/document-edit/trace.rbel.md")
    (documents "areas/rbel"
      '("bel" "rbel" "cli" "repl" "repl-reader" "repl-start" "scratch" "subprocess"
        "stdlib" "stdlib/record" "stdlib/json-aliases" "stdlib/json/json"
        "stdlib/json/schema" "stdlib/toml" "stdlib/yaml" "compact-integer-comparison"
        "exact-arithmetic" "large-integers"))
    (documents "areas/cwp" '("cwp" "declarations" "grants" "pack-composition"))
    (documents "areas/cwr" '("runtime" "builtin" "discovery" "adapters/software" "adapters/graph-log"))
    (documents log-project '("log" "runner"))))
```

Cargo selects crate versions from the lockfile. The build needs Python
and pkg-config and links the interpreter against SQLite.

The [chat adapter](../../../projects/teamworkloop/io.ts) and the
[room store](../../../projects/teamworkloop/common.rbel.md#find-the-room)
both look for `rbel-log` under `target/debug`. Installing a link to the
release binary at `binaryPath` lets the packaged scripts use the same
path they use in a development checkout.

```rbel code
(set binary "rbel-log")
(set build-fields
  (record/create
    "name" "teamworkloop"
    "system" "x86_64-linux"
    "binary" binary
    "cargoRoot" log-project
    "binaryPath" (append log-project "/target/debug/" binary)
    "buildInputs" '("python3" "pkg-config")
    "libraries" '("sqlite")
    "rustSources" (list bootstrap host-project (append log-project "/src"))
    "belSources" "areas/rbel"
    "buildFiles" build-files
    "runtimeFiles" runtime-files))
```

## Generating the manifest

Nix needs the file lists in the manifest to build `rbel-log`, the
interpreter that generates the manifest. Checking in the JSON lets
Nix start from a clean checkout.

After changing a setting, use a previously built interpreter to
[regenerate the JSON](README.md#change-the-service) and commit both
files together. The package build should run the new interpreter on
this document and reject any difference between its output and the
checked-in file. Even reordering the groups below changes the bytes
the build compares.

```rbel code
(set service (append build-fields dependency-fields storage-fields
                     startup-fields network-fields))
```

The [JSON encoder](../../rbel/stdlib/json-aliases.rbel.md) needs a
schema that tells it how to write each field. For example, `port` is
a string, while `arguments` is an array of strings.

For each pair, `field-schema` keeps the key and uses `string?` to
choose between those two types. In RBel an empty list also passes
`string?`. If the launcher ever needs an empty argument list, this
rule will need to change to produce `[]` instead of `""`.

```rbel code
(define-function field-schema (field)
  (if (string? (second field))
      (json/schema/property (first field) (json/schema/types/string))
      (json/schema/property (first field) (json/schema/types/array)
        (json/schema/items (json/schema/types/string)))))
```

```rbel example=service-field-schema
(field-schema '("port" "8142"))
=> ("port" (("type" "string")))

(field-schema '("arguments" ("chat" "host")))
=> ("arguments" (("type" "array") ("items" (("type" "string")))))
```

Mapping `field-schema` over the assembled pairs gives the encoder a
schema for the complete service.

```rbel code
(set schema (list (json/schema/types/object)
                  (apply json/schema/properties (map service field-schema))))
```

The network example below encodes the actual settings in
`network-fields`. If you change the local port to `"8143"`, update
only `port` in the expected JSON. The `field-schema` example above
can keep `"8142"` because it tests a literal string independently of
the host’s settings.

```rbel example=service-network
(json/encode network-fields
  (list (json/schema/types/object)
        (apply json/schema/properties (map network-fields field-schema))))
=> "{\"loopback\":\"127.0.0.1\",\"port\":\"8142\",\"privatePort\":\"18400\",\"desktopPort\":\"18401\"}"
```

The generator writes the complete object and a final newline to standard
output. Binding the result of `rbel/write-text` keeps the interpreter
from printing an extra `nil` after the JSON. The
[regeneration command](README.md#change-the-service) saves those bytes
in `service.generated.json`.

```rbel code
(set result (rbel/write-text (append (json/encode service schema) (list \lf)) rbel/stdout))
```
