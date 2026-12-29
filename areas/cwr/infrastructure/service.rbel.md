# Package one graph

This record is the source for both Nix and the installed launcher. Generate
service.json with rbel-log (see README). Nix needs it before compiling the
interpreter, then runs this document with the new binary and checks every
byte. Keep the record public. It describes paths, never their contents.

```rbel code
(namespace nil)
(define-function paths (base names suffix)
  (map names (function (name) (append base "/" name suffix))))
(define-function documents (base names) (paths base names ".rbel.md"))
(set app "projects/teamworkloop" log-project "projects/rbel-log"
     host-project "coworkers/rbel-host" bootstrap "coworkers/rbel-bootstrap"
     terminal "areas/cwr/adapters/graph-terminal.rbel.md"
     room "room" loopback "127.0.0.1" binary "rbel-log")
```

## Build the interpreter and select runtime files

The store and io.ts both resolve the executable under target/debug,
even when Cargo builds it in release mode. The only external TypeScript
module is pinned separately so launch works with an empty cache.

```rbel code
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
(set manager "areas/cwr/graph-server")
(set runtime-files
  (append (list terminal)
    (documents "areas/cwr" '("runtime"))
    (documents manager '("pack" "organization"))
    (paths manager '("server" "chat" "route" "organizations" "recovery") ".ts")
    (documents app '("chat" "common" "coordination-input" "worker" "cwr"
                     "pack" "assistant" "directory" "intent"))
    (paths app '("graph_manager" "io" "intent" "customer_setup" "wire" "existing_graph" "hosted_refs"
                 "uuid_refs" "graph_ref" "worker_transport" "action_refs" "codex_checkpoint"
                 "attachments" "latency" "graph_base" "room_host" "graph_protocol" "slow_store"
                 "activity" "resume" "restart" "status") ".ts")))
```

## Launch, storage and health

Only an explicit private IPv4 interface selects the IAP port. The Desktop
endpoint belongs to the laptop, separate from the server listener.

```rbel code
(set service
  (list
    '("name" "teamworkloop") '("system" "x86_64-linux")
    (list "binary" binary) (list "cargoRoot" log-project)
    (list "binaryPath" (append log-project "/target/debug/" binary))
    '("buildInputs" ("python3" "pkg-config"))
    '("libraries" ("sqlite"))
    (list "rustSources" (list bootstrap host-project (append log-project "/src")))
    '("belSources" "areas/rbel")
    (list "buildFiles" build-files) (list "runtimeFiles" runtime-files)
    '("dependencies" ("deno" "openssl" "coreutils"))
    (list "importers" (list (append app "/customer_setup.ts")
                            (append app "/graph_manager.ts") (append manager "/server.ts")))
    '("manager" "manager") '("managementPort" "24100") '("firstChildPort" "24101")
    '("module" "jsr:@std/streams@1/text-line-stream")
    '("moduleURL" "https://jsr.io/@std/streams/1.2.0/text_line_stream.ts")
    '("moduleHash" "e2c277bfd3f5b5a9506711f11cf3d0850fd3e84bd3c3f5acbe6c807674f205e1")
    '("moduleFile" "text_line_stream.ts")
    '("stateMount" "/state") (list "room" room) '("cache" "deno")
    '("user" "10001:10001")
    (list "entry" (append app "/io.ts"))
    (list "arguments" (list "chat" "host" room "--status"))
    (list "health" (append app "/status.ts")) '("healthy" "running")
    (list "loopback" loopback) '("port" "8142")
    '("privatePort" "18400") '("desktopPort" "18401")))
```

## Encode strings and lists of strings

```rbel code
(define-function field-schema (field)
  (if (string? (second field))
      (json/schema/property (first field) (json/schema/types/string))
      (json/schema/property (first field) (json/schema/types/array)
        (json/schema/items (json/schema/types/string)))))
(set schema (list (json/schema/types/object)
                  (apply json/schema/properties (map service field-schema))))
(rbel/write-text (append (json/encode service schema) (list \lf)) rbel/stdout)
```
