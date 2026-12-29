import { type Organization, Organizations } from "./organizations.ts";
import { DatabaseSync } from "node:sqlite";
import { join, resolve } from "node:path";
import { TextLineStream } from "jsr:@std/streams@1/text-line-stream";
import { startHost } from "../../../projects/teamworkloop/graph_manager.ts";
import { printValue, readCall } from "../../../projects/teamworkloop/wire.ts";

export const create = "@graph_server--create--graph";
export const list = "@graph_server--list--graphs";
export const start = "@graph_server--start--graph";
export const stop = "@graph_server--stop--graph";
type Action = typeof create | typeof list | typeof start | typeof stop;
type Request = {
  action: Action;
  requestId: string;
  name?: string;
  pack?: string;
  graphRef?: string;
};
type Row = {
  slot: number;
  owner: string;
  request: string;
  port: number;
  id: string | null;
};
type Host = Awaited<ReturnType<typeof startHost>>;
const repo = resolve(import.meta.dirname!, "../../..");
const bind = "127.0.0.1";

// Only trusted host code binds identity, policy and the private reply sink.
// Never deserialize these from the request.
export type Session = {
  principal: string;
  grants: () => readonly Action[];
  deliver: (invitation: Uint8Array) => void | Promise<void>;
};

export class GraphServer {
  private db: DatabaseSync;
  private organizations: Organizations;
  private lock: Deno.FsFile;
  private hosts = new Map<number, Host>();
  private tail = Promise.resolve();
  private closed = false;

  constructor(private root: string, private firstPort: number) {
    for (
      const key of [
        "TEAMWORKLOOP_GRAPH_BASE",
        "TEAMWORKLOOP_GRAPH_NAMES",
        "TEAMWORKLOOP_GRAPH_ALIAS",
      ]
    ) {
      if (Deno.env.has(key)) throw Error("Use a clean graph environment");
    }
    const stat = Deno.lstatSync(root);
    if (
      !root.startsWith("/") || !stat.isDirectory || stat.uid !== Deno.uid() ||
      stat.mode! & 0o077 || !Number.isInteger(firstPort) || firstPort < 1024 ||
      firstPort > 65535
    ) {
      throw Error("Expected private absolute directory and unprivileged port");
    }
    this.lock = Deno.openSync(join(root, "manager.lock"), {
      create: true,
      write: true,
      mode: 0o600,
    });
    try {
      if (!this.lock.tryLockSync(true)) throw Error("Manager already running");
      this.db = new DatabaseSync(join(root, "registry.sqlite"));
      this.db.exec(`CREATE TABLE IF NOT EXISTS rooms (
        slot INTEGER PRIMARY KEY, owner TEXT NOT NULL, request TEXT NOT NULL,
        port INTEGER UNIQUE NOT NULL CHECK(port BETWEEN 1024 AND 65535),
        id TEXT UNIQUE, UNIQUE(owner, request));
        CREATE TABLE IF NOT EXISTS lifecycle (
          seq INTEGER PRIMARY KEY, slot INTEGER NOT NULL, action TEXT NOT NULL,
          request TEXT NOT NULL, UNIQUE(slot, action, request))`);
      this.organizations = new Organizations(this.db);
    } catch (e) {
      this.lock.close();
      throw e;
    }
  }

  private room(row: Row) {
    return join(this.root, "room-" + row.slot);
  }

  private async start(row: Row) {
    const room = this.room(row);
    const pin = join(room, "uuid-graph");
    if (row.id && Deno.readTextFileSync(pin) !== row.id) {
      throw Error("Graph identity mismatch");
    }
    if (!this.hosts.has(row.slot)) {
      const host = await startHost(bind, row.port, [
        "host",
        room,
        "--bind",
        bind,
        "--port",
        String(row.port),
      ], {
        TEAMWORKLOOP_INVITE_HOST: bind,
        TEAMWORKLOOP_UUID_REFS: "1",
      });
      this.hosts.set(row.slot, host);
      void host.exited.then(() => this.hosts.delete(row.slot));
    }
    const id = Deno.readTextFileSync(pin);
    if (!/^cwp:\/\/[0-9a-f-]{36}$/.test(id) || (row.id && row.id !== id)) {
      throw Error("Unexpected graph identity");
    }
    this.db.prepare("UPDATE rooms SET id=? WHERE slot=?").run(id, row.slot);
    return id;
  }

  private async change(
    row: Row,
    action: typeof start | typeof stop,
    requestId: string,
  ) {
    // A delayed retry must not undo a later command, even after manager restart.
    if (
      this.db.prepare(
        "SELECT 1 FROM lifecycle WHERE slot=? AND action=? AND request=?",
      ).get(row.slot, action, requestId)
    ) return;
    if (action === start) {
      await this.start(row);
    } else {
      await this.hosts.get(row.slot)?.stop();
    }
    this.db.prepare("INSERT INTO lifecycle(slot,action,request) VALUES (?,?,?)")
      .run(row.slot, action, requestId);
  }

  private serialize<T>(work: () => Promise<T>) {
    if (this.closed) return Promise.reject(Error("Manager closed"));
    const result = this.tail.then(work);
    this.tail = result.then(() => {}, () => {});
    return result;
  }

  restore() {
    return this.serialize(async () => {
      for (
        const row of this.db.prepare(
          `SELECT * FROM rooms WHERE id IS NOT NULL AND
          coalesce((SELECT action FROM lifecycle WHERE lifecycle.slot=rooms.slot
                    ORDER BY seq DESC LIMIT 1),'') <> ?`,
        ).all(stop)
      ) {
        await this.start(row as Row);
      }
    });
  }

  invoke(session: Session, request: Request) {
    return this.serialize(async () => {
      const { principal } = session;
      const { action, requestId, graphRef } = request;
      const pack = request.pack === undefined ? "playground" : request.pack;
      const name = action === create && request.name === undefined
        ? (pack === "playground" ? "Playground" : "Coworker Labs, PBC")
        : request.name;
      if (
        ![principal, requestId].every((x) =>
          typeof x === "string" && /^[a-zA-Z0-9._:/-]{1,200}$/.test(x)
        ) ||
        ![create, list, start, stop].includes(action) ||
        (action !== create && request.pack !== undefined) ||
        (action === create &&
          (Object.keys(request).some((k) =>
            !["action", "requestId", "pack", "name"].includes(k)
          ) ||
            !["playground", "coworker-labs"].includes(pack) ||
            typeof name !== "string" || !/^[a-zA-Z., ]{1,64}$/.test(name))) ||
        ((action === start || action === stop)
          ? (name !== undefined || typeof graphRef !== "string" ||
            !/^cwp:\/\/[0-9a-f-]{36}$/.test(graphRef))
          : graphRef !== undefined) ||
        (name !== undefined && typeof name !== "string")
      ) throw Error("Invalid request");
      // Issue lifecycle grants only for a room owned by this principal.
      // The serialized call keeps the selected row stable through execution.
      const target = graphRef
        ? this.db.prepare("SELECT * FROM rooms WHERE owner=? AND id=?")
          .get(principal, graphRef) as Row | undefined
        : undefined;
      const grants = session.grants();
      const existing = action === create
        ? this.db.prepare(
          "SELECT * FROM rooms WHERE owner=? AND request=?",
        ).get(principal, requestId) as Row | undefined
        : undefined;
      const saved = existing && this.organizations.resources(existing.slot);
      const child = new Deno.Command(
        join(repo, "projects/rbel-log/target/debug/rbel-log"),
        {
          cwd: repo,
          args: [":memory:", join(import.meta.dirname!, "pack.rbel.md")],
          stdin: "piped",
          stdout: "piped",
        },
      ).spawn();
      const writer = child.stdin.getWriter();
      const lines = child.stdout.pipeThrough(new TextDecoderStream())
        .pipeThrough(new TextLineStream()).getReader();
      const send = (value: unknown) =>
        writer.write(new TextEncoder().encode(printValue(value) + "\n"));
      let created: Row | undefined;
      let organization: Organization | undefined;
      try {
        await send([
          principal,
          Number(grants.includes(create)),
          Number(grants.includes(list)),
          Number(!!target && grants.includes(start)),
          Number(!!target && grants.includes(stop)),
          action,
          requestId,
          graphRef ?? name ?? [],
          pack,
          pack === "coworker-labs"
            ? saved?.map(([id]) => id) ??
              Array.from({ length: 3 }, () => crypto.randomUUID())
            : [],
        ]);
        while (true) {
          const { value } = await lines.read();
          if (!value) throw Error("Missing management reply");
          const [op, data, key, resources] = readCall(value);
          if (op === "conflict") throw Error("Conflicting create request");
          if (op === "denied" || !session.grants().includes(action)) {
            throw Error("Denied");
          }
          if (
            ((op === "start" && action === start) ||
              (op === "stop" && action === stop)) &&
            principal === data && target && key === target.id
          ) {
            await this.change(target, action, requestId);
            await send([this.organizations.name(target.slot), graphRef]);
          } else if (op === "registry" && action === list) {
            const rows = this.db.prepare(
              `SELECT owner,coalesce(name,'Playground') AS name,id
               FROM rooms LEFT JOIN organizations USING(slot)
               WHERE id IS NOT NULL AND owner=? ORDER BY slot`,
            ).all(principal);
            await send(rows.map(({ owner, name, id }) => [owner, name, id]));
          } else if (
            op === "ensure" && action === create && principal === data &&
            requestId === key
          ) {
            // Only the admitted RBel pack can supply initial resources.
            if ((pack === "coworker-labs") !== Array.isArray(resources)) {
              throw Error("Denied");
            }
            organization = resources as Organization | undefined;
            if (
              existing && (this.organizations.name(existing.slot) !== name ||
                JSON.stringify(saved) !== JSON.stringify(organization))
            ) {
              await send("conflict");
              continue;
            }
            created = existing ??
              this.organizations.reserve(
                principal,
                requestId,
                this.firstPort,
                name!,
                organization,
              ) as Row;
            created.id ??= await this.start(created);
            await send([name, created.id]);
          } else if (op === "ok" && Array.isArray(data)) {
            if (action === create) {
              if (
                !created || data.length !== 1 || data[0][1] !== created.id
              ) throw Error("Denied");
              await session.deliver(
                Deno.readFileSync(join(this.room(created), "randall.invite")),
              );
            }
            return (data as string[][]).map(([name, id]) => ({
              name,
              id,
              ...(organization ? { organization } : {}),
            }));
          } else throw Error("Unexpected management reply");
        }
      } finally {
        await writer.close().catch(() => {});
        await child.status;
      }
    });
  }

  async close() {
    this.closed = true;
    await this.tail;
    await Promise.all(Array.from(this.hosts.values(), (host) => host.stop()));
    this.db.close();
    this.lock.close();
  }
}
