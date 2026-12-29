# How the CWR chat host starts

The [chat host](../../../projects/teamworkloop/chat.rbel.md) runs the
coworker runtime (CWR). People use Workloop to join conversations in
a graph. The host calls that shared space a *room*. The room directory
holds the graph’s identity and history, so replacing the software can
leave conversations and links intact.

Edit this [RBel](../../rbel/rbel.rbel.md) document to change which room
the host opens, how it reports its status or where it listens. It generates
the [manifest](service.generated.json) that [start.ts](start.ts) reads. To change
which files ship or where the container expects its data, edit
[package.rbel.md](package.rbel.md).

## Which graph opens on startup?

The [launcher](launcher) changes to the state directory supplied at
startup. In the container that’s `/state`. The default directory name is
`room`, so the host opens `/state/room`. If the directory is missing,
the host [creates a new graph](../../../projects/teamworkloop/chat.rbel.md#host)
with its own identity, private key, certificate and invitations.

Changing `(set room "room")` to `(set room "other")` directs both the host
and its status check to `/state/other`. The old graph stays in
`/state/room`. Switching back reopens it if the same state directory
is still attached.

### What survives a restart?

The host runs two copies of the RBel interpreter, `rbel-log`. One tracks
connections in memory. The other records messages in the graph’s database.
A restart drops the connections. When Workloop reconnects, the host can
replay the messages people missed.

Keeping the [complete room directory](README.md#what-must-survive-replacement)
across package updates preserves the database, credentials and
[graph links](../../../projects/teamworkloop/README.md#copy-and-reopen-graph-links).
Deno, which runs the TypeScript scripts, can rebuild its separate cache
in `/state/deno`.

Each group of settings is a [record](../../rbel/stdlib/record.rbel.md#create-a-record).
`record/create` takes each key followed by its value and returns a list
of pairs in the same order. In `"room" room`, the quoted string names
the field and the variable supplies the directory name.

```rbel code
(set room "room")
(set storage-fields
  (record/create
    "room" room
    "cache" "deno"))
```

## How do startup and status stay in sync?

For a normal start, [start.ts](start.ts) loads the `entry` script,
[io.ts](../../../projects/teamworkloop/io.ts), and passes it
`chat host room --status` plus the listening address and port.
`chat host` selects the host, `room` names its directory and `--status`
opens a local Unix socket for read-only queries.

For a status check, the launcher runs the `health` script,
[status.ts](../../../projects/teamworkloop/status.ts), against the same
directory. It reads the socket without joining the room. Removing
`--status` would leave the script with no socket to query. The
[smoke test](smoke.py) compares the reported state with `healthy`.

Both scripts live under `app`. The function `append` joins that path
to each filename.

```rbel code
(set app "projects/teamworkloop")
(set startup-fields
  (record/create
    "entry" (append app "/io.ts")
    "arguments" (list "chat" "host" room "--status")
    "health" (append app "/status.ts")
    "healthy" "running"))
```

## Which port changes?

By default the host listens on `127.0.0.1:8142`. A numeric port argument
overrides `port` for one launch. To make `8143` the default, change
`port` to `"8143"` below and update the [network example](#generating-the-manifest),
[launcher test](start_test.ts) and [README](README.md#desktop-through-iap).

That change leaves both ends of the remote connection alone. Workloop
uses the address in the desktop invitation, `127.0.0.1:18401` on the
laptop. An Identity-Aware Proxy (IAP) tunnel forwards that local port
(`desktopPort`) to `18400` (`privatePort`) on the host’s private address.
Changing `desktopPort` affects new desktop invitations. Existing copies
still point to the old port.

```rbel code
(set loopback "127.0.0.1")
(set network-fields
  (record/create
    "loopback" loopback
    "port" "8142"
    "privatePort" "18400"
    "desktopPort" "18401"))
```

## How does the host manage several graphs?

With `--manage`, [start.ts](start.ts) uses the `manager` directory
under the state directory for the graph registry. Changing `manager`
changes where the host looks for registered graphs. The first child
graph’s listener starts at `firstChildPort`.

With both `--manage` and `--private`, the router listens on
`privatePort` and forwards management traffic to `managementPort`
on loopback. See [Run Graph Server](management.md) for setup.

```rbel code
(set manager-fields
  (record/create
    "manager" "manager"
    "managementPort" "24100"
    "firstChildPort" "24101"))
```

## Generating the manifest

After changing these settings, [regenerate the manifest](README.md#change-the-service-or-package).
The package build checks the JSON against this document. It uses
`room`, `cache` and `health` to prepare the shell launcher and installs
the full manifest for `start.ts`. Editing the JSON alone fails the check.

`append` joins the groups of settings into one list of pairs.

```rbel code
(set service (append storage-fields startup-fields network-fields manager-fields))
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
[regeneration command](README.md#change-the-service-or-package) saves those bytes
in `service.generated.json`.

```rbel code
(set result (rbel/write-text (append (json/encode service schema) (list \lf)) rbel/stdout))
```
