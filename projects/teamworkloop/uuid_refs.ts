// Open under host.lock. Keep claims in the active graph database so SQLite
// backup and add_member carry the same mapping as the committed log. The
// room pin detects a lost database or a different graph at the same path.
import { parseGraphRef } from "./graph_ref.ts";
import { join, resolve } from "node:path";
import { DatabaseSync } from "node:sqlite";

type Key = number | string;
export type Binding = { collection: string; key: Key; ref?: string };
const uuid =
  /^[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/;
function bookmark(collection: string) {
  return collection === "messages" || collection === "conversations";
}
export function isUuidRef(ref: string) {
  return ref.startsWith("cwp://") && uuid.test(ref.slice(6));
}
const kinds = new Set([
  "messages",
  "conversations",
  "intents",
  "advances",
  "invocations",
  "actors",
  "coworkers",
  "actions",
  "bullets",
  "grades",
  "versions",
  "checkpoints",
  "grants",
  "outcomes",
  "attachments",
  "participants",
  "responses",
  "schedules",
  "requests",
  "receipts",
]);
const legacy =
  /^cwp:\/\/(?:[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?\.)+[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?\/graphs\/[a-z0-9][a-z0-9_-]{0,127}$/;

export function fresh() {
  const bytes = crypto.getRandomValues(new Uint8Array(16));
  let ms = Date.now();
  for (let i = 5; i >= 0; i--) {
    bytes[i] = ms % 256;
    ms = Math.floor(ms / 256);
  }
  bytes[6] = (bytes[6] & 15) | 0x70;
  bytes[8] = (bytes[8] & 63) | 0x80;
  const h = bytes.toHex();
  return [
    h.slice(0, 8),
    h.slice(8, 12),
    h.slice(12, 16),
    h.slice(16, 20),
    h.slice(20),
  ].join("-");
}

function transaction<T>(db: DatabaseSync, fn: () => T): T {
  db.exec("BEGIN IMMEDIATE");
  try {
    const result = fn();
    db.exec("COMMIT");
    return result;
  } catch (error) {
    db.exec("ROLLBACK");
    throw error;
  }
}

function encode(collection: string, key: Key) {
  if (
    !kinds.has(collection) ||
    !(typeof key === "string"
      ? key.length
      : Number.isSafeInteger(key) && key > 0)
  ) throw Error("Invalid durable key");
  // Keep numeric checkpoints distinct from opaque keys such as "8".
  return JSON.stringify(key);
}

// The graph log uses tagged lists and exact decimal integers. A response
// is addressed by its source message in the hosted stop/retry interface.
function resourceId(key: unknown[], kind: string) {
  const [tag, graph, type, id] = key;
  if (
    tag !== "list" || key.length !== 4 ||
    !Array.isArray(graph) || graph[0] !== "symbol" || graph[1] !== "launch" ||
    !Array.isArray(type) || type[0] !== "symbol" || type[1] !== kind ||
    !Array.isArray(id) || id[0] !== "integer" ||
    typeof id[1] !== "string" || !/^[1-9][0-9]*$/.test(id[1]) ||
    !Number.isSafeInteger(Number(id[1]))
  ) throw Error("Invalid graph resource");
  return Number(id[1]);
}

function readPin(path: string) {
  try {
    return Deno.readTextFileSync(path);
  } catch (e) {
    if (!(e instanceof Deno.errors.NotFound)) throw e;
  }
}

function savePin(folder: string, path: string, root: string) {
  const tmp = path + ".new";
  using file = Deno.openSync(tmp, {
    write: true,
    create: true,
    truncate: true,
    mode: 0o600,
  });
  const data = new TextEncoder().encode(root);
  if (file.writeSync(data) !== data.length) throw Error("Incomplete graph pin");
  file.syncSync();
  Deno.renameSync(tmp, path);
  using dir = Deno.openSync(folder, { read: true });
  dir.syncSync();
}

export class UuidRefs {
  private constructor(
    private db: DatabaseSync,
    readonly graphRef: string,
    private base?: string,
  ) {}

  // This host-local name is never written into canonical refs or the log.
  localAlias?: string;

  // Shared, exact paths for cwr_resolve_ref only. Never expand names in
  // lookup(), which also admits write targets and action arguments.
  private names = new Map<string, string>();

  configureNames(entries: unknown) {
    if (!Array.isArray(entries)) throw Error("Expected graph name bindings");
    const names = new Map<string, string>();
    const directories = new Set<string>();
    for (const entry of entries) {
      if (!Array.isArray(entry) || entry.length !== 2) {
        throw Error("Expected [name, ref]");
      }
      const [name, target] = entry;
      if (
        typeof name !== "string" || !name.startsWith("~@/") ||
        names.has(name) || directories.has(name)
      ) throw Error("Invalid or conflicting graph name");
      let path = "~@";
      for (const part of name.slice(3).split("/")) {
        if (!/^[a-z][a-z0-9_-]{0,63}$/.test(part) || names.has(path)) {
          throw Error("Invalid graph name segment or prefix");
        }
        directories.add(path);
        path += "/" + part;
        if (parseGraphRef(path, this.graphRef)) {
          throw Error("Reserved UUID path");
        }
      }
      if (
        typeof target !== "string" || !target.startsWith("cwp://") ||
        (!isUuidRef(target) && !parseGraphRef(target, this.graphRef)) ||
        !["messages", "conversations"].some((kind) =>
          typeof this.lookup(kind, target) === "number"
        )
      ) throw Error("Expected an existing message or conversation UUID ref");
      names.set(name, target);
    }
    this.names = names;
  }

  expandName(ref: string) {
    return this.names.get(ref) ?? ref;
  }

  static open(folder: string, legacyBase?: string) {
    return this.load(folder, legacyBase);
  }

  // The host validates the selected store under the room lock before adoption.
  static host(folder: string, store: string, base?: string) {
    return this.load(folder, base, { bindings: [] }, store);
  }

  // Explicit, trusted migration. Imports and log backfill commit together.
  // Supply graphRef when restoring a recorded mapping, never from a link.
  static migrate(
    folder: string,
    legacyBase?: string,
    bindings: Iterable<Binding> = [],
    graphRef?: string,
  ) {
    return this.load(folder, legacyBase, { bindings, graphRef });
  }

  private static load(
    folder: string,
    base?: string,
    plan?: { bindings: Iterable<Binding>; graphRef?: string },
    validatedStore?: string,
  ) {
    if (base !== undefined && !legacy.test(base)) {
      throw Error("Invalid legacy graph base");
    }
    const saved = readPin(join(folder, "graph-base"));
    if (saved !== undefined && saved.trim() !== base) {
      throw Error("Legacy graph base mismatch");
    }
    const path = join(folder, "uuid-graph");
    const pin = readPin(path);
    // Same precedence as chat.rbel.md after a room membership upgrade.
    const files = new Set(Array.from(Deno.readDirSync(folder), (e) => e.name));
    const store = [
      "protocol-eng.sqlite",
      "protocol-prod.sqlite",
      "launch-v4.sqlite",
      "launch-v3.sqlite",
      "launch.sqlite",
    ].find((n) => files.has(n));
    if (!store && pin !== undefined) throw Error("Missing graph database");
    const database = join(folder, store ?? "launch.sqlite");
    if (validatedStore && resolve(validatedStore) !== resolve(database)) {
      throw Error("Unexpected graph store");
    }
    const db = new DatabaseSync(database);
    try {
      db.exec(
        "PRAGMA busy_timeout=5000; PRAGMA synchronous=FULL; PRAGMA fullfsync=ON",
      );
      const refs = transaction(db, () => {
        const table = (name: string) =>
          !!db.prepare(
            "SELECT 1 FROM sqlite_schema WHERE type='table' AND name=?",
          ).get(name);
        const log = table("log");
        if (!table("uuid_identity")) {
          if (pin !== undefined || table("uuid_claims")) {
            throw Error("Missing graph identity");
          }
          // A killed first transaction can leave an empty SQLite file.
          // Never adopt an unrelated database in its place.
          if (!log && db.prepare("SELECT 1 FROM sqlite_schema LIMIT 1").get()) {
            throw Error("Unrecognized existing graph store");
          }
          if (log && !plan) {
            throw Error("Explicit UUID migration required");
          }
          const root = plan?.graphRef ?? "cwp://" + fresh();
          db.exec(`CREATE TABLE uuid_identity (
            singleton INTEGER PRIMARY KEY CHECK(singleton=1), version INTEGER NOT NULL,
            root TEXT NOT NULL, base TEXT, through INTEGER NOT NULL
          ) STRICT;
          CREATE TABLE uuid_claims (
            collection TEXT NOT NULL, local_key TEXT NOT NULL, id TEXT NOT NULL UNIQUE,
            PRIMARY KEY(collection,local_key)
          ) STRICT`);
          db.prepare("INSERT INTO uuid_identity VALUES(1,1,?,?,0)").run(
            root,
            base ?? null,
          );
        }
        // An existing UUID graph can acquire its first published alias once.
        if (validatedStore && base && saved?.trim() === base) {
          db.prepare(
            "UPDATE uuid_identity SET base=? WHERE singleton=1 AND base IS NULL",
          ).run(base);
        }
        const row = db.prepare("SELECT * FROM uuid_identity WHERE singleton=1")
          .get();
        const root = row?.root;
        if (
          !row || row.version !== 1 || typeof root !== "string" ||
          !root.startsWith("cwp://") || !uuid.test(root.slice(6)) ||
          row.base !== (base ?? null) || (pin !== undefined && root !== pin) ||
          (plan?.graphRef !== undefined && root !== plan.graphRef) ||
          !table("uuid_claims")
        ) throw Error("Graph binding mismatch");
        const refs = new UuidRefs(db, root, base);
        if (plan) {
          for (const binding of plan.bindings) refs.claim(binding);
        }
        if (log) refs.inventory(Number(row.through));
        else if (row.through !== 0) throw Error("Missing graph log");
        return refs;
      });
      // A crash between commit and rename can only recover the same root.
      if (pin === undefined) savePin(folder, path, refs.graphRef);
      return refs;
    } catch (error) {
      db.close();
      throw error;
    }
  }

  close() {
    this.db.close();
  }
  [Symbol.dispose]() {
    this.close();
  }

  // Resume after legacy-only operation or a crash between a durable post
  // and its first projection. Never dispatch work or rewrite log entries.
  private inventory(through: number) {
    const head = Number(
      this.db.prepare("SELECT max(position) AS n FROM log").get()?.n,
    );
    if (!Number.isSafeInteger(through) || through < 0 || head < through) {
      throw Error("Graph log moved backwards");
    }
    if (head === through) return;
    for (
      const row of this.db.prepare(
        "SELECT position,entry FROM log WHERE position>? ORDER BY position",
      ).iterate(through)
    ) {
      const entry = JSON.parse(String(row.entry));
      if (row.position !== ++through || entry[0] !== "list") {
        throw Error("Invalid graph log");
      }
      if (through === 1) {
        if (entry[1]?.[1] !== "cwr-log-v1" || entry[2]?.[1] !== "launch") {
          throw Error("Unknown graph log");
        }
        continue;
      }
      for (
        const commit of entry[1]?.[1] === "batch" ? entry.slice(2) : [entry]
      ) {
        if (commit[1]?.[1] !== "commit") throw Error("Unknown graph record");
        for (const record of commit[3]?.slice(1) ?? []) {
          const key = record[1], kind = key[2]?.[1];
          if (kind === "message" || kind === "conversation") {
            this.claim({ collection: kind + "s", key: resourceId(key, kind) });
          } else if (kind === "response") {
            resourceId(key, kind);
            const source = record[4].find((field: unknown) =>
              Array.isArray(field) && field[1]?.[1] === "source_message_ref"
            )?.[2];
            const id = resourceId(source, "message");
            if (!this.find("messages", id)) {
              throw Error("Missing response source");
            }
            this.claim({ collection: "invocations", key: id });
          }
        }
      }
    }
    this.db.prepare("UPDATE uuid_identity SET through=?").run(through);
  }

  backfill(bindings: Iterable<Binding>) {
    transaction(this.db, () => {
      for (const binding of bindings) this.claim(binding);
    });
  }

  private find(collection: string, key: Key) {
    const row = this.db.prepare(
      "SELECT id FROM uuid_claims WHERE collection=? AND local_key=?",
    ).get(collection, encode(collection, key));
    return row ? this.graphRef + "/" + collection + "/" + row.id : undefined;
  }

  private claim({ collection, key, ref }: Binding) {
    if (ref && bookmark(collection) && isUuidRef(ref)) {
      ref = this.graphRef + "/" + collection + "/" + ref.slice(6);
    }
    const previous = this.find(collection, key);
    if (previous !== undefined) {
      if (ref !== undefined && previous !== ref) {
        throw Error("Conflicting UUID mapping");
      }
      return previous;
    }
    const prefix = this.graphRef + "/" + collection + "/";
    const id = ref === undefined ? fresh() : ref.slice(prefix.length);
    if (
      !uuid.test(id) || id === this.graphRef.slice(6) ||
      (ref !== undefined && ref !== prefix + id)
    ) throw Error("Invalid UUID mapping");
    this.db.prepare("INSERT INTO uuid_claims VALUES(?,?,?)").run(
      collection,
      encode(collection, key),
      id,
    );
    return prefix + id;
  }

  // Only project trusted durable keys after admission. A replay never
  // consults the clock or draws randomness for an existing binding.
  ref(collection: string, key: Key): string {
    const qualified = this.find(collection, key) ??
      transaction(this.db, () => this.claim({ collection, key }));
    return bookmark(collection)
      ? "cwp://" + qualified.split("/").at(-1)
      : qualified;
  }

  lookup(collection: string, ref: string): Key | undefined {
    if (!kinds.has(collection) || typeof ref !== "string") return;
    const parsed = parseGraphRef(ref, this.graphRef, this.localAlias);
    if (parsed || (bookmark(collection) && isUuidRef(ref))) {
      // A live reader cannot satisfy a historical request.
      if (parsed && (parsed.checkpoint || parsed.collection !== collection)) {
        return;
      }
      const id = parsed?.key ?? ref.slice(6);
      const row = this.db.prepare(
        "SELECT local_key FROM uuid_claims WHERE collection=? AND id=?",
      ).get(collection, id);
      if (row) return JSON.parse(String(row.local_key));
    }
    if (
      !this.base ||
      (collection !== "messages" && collection !== "conversations")
    ) return;
    const alias = this.base + "/" + collection + "/";
    if (!ref.startsWith(alias)) return;
    const raw = ref.slice(alias.length);
    const key = Number(raw);
    if (
      Number.isSafeInteger(key) && key > 0 && String(key) === raw &&
      this.find(collection, key)
    ) return key;
  }
}
