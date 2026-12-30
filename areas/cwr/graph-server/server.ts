import { RoomViews } from "./views.ts";
import { installLaunch, type LaunchImport } from "./import_launch.ts";
import { type Organization, Organizations } from "./organizations.ts";
import { DatabaseSync } from "node:sqlite";
import { join, resolve } from "node:path";
import { TextLineStream } from "jsr:@std/streams@1/text-line-stream";
import { startHost } from "../../../projects/teamworkloop/graph_manager.ts";
import { printValue, readCall } from "../../../projects/teamworkloop/wire.ts";
import {
  bundle,
  ownedBackup,
  recover,
  type Registration,
  save,
} from "./recovery.ts";

export const create = "@graph_server--create--graph";
export const list = "@graph_server--list--graphs";
export const start = "@graph_server--start--graph";
export const stop = "@graph_server--stop--graph";
export const snapshot = "@graph_server--snapshot--graph";
export const restore = "@graph_server--restore--graph";
type Action =
  | typeof snapshot
  | typeof restore
  | typeof create
  | typeof list
  | typeof start
  | typeof stop;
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
  readonly views = new RoomViews();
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
        CREATE TABLE IF NOT EXISTS launch_imports (
          slot INTEGER PRIMARY KEY REFERENCES rooms(slot), base TEXT NOT NULL);
        CREATE TABLE IF NOT EXISTS lifecycle (
          seq INTEGER PRIMARY KEY, slot INTEGER NOT NULL, action TEXT NOT NULL,
          request TEXT NOT NULL, UNIQUE(slot, action, request))`);
      this.organizations = new Organizations(this.db);
    } catch (e) {
      this.lock.close();
      throw e;
    }
  }

  // Local operator API only. No wire action can import a store.
  importLaunch(input: LaunchImport) {
    return this.serialize(async () =>
      installLaunch(this.db, this.root, this.firstPort, input)
    );
  }

  // Only expose registered, currently supervised loopback listeners.
  activePort(id: string) {
    if (this.closed) return;
    const row = this.db.prepare("SELECT slot, port FROM rooms WHERE id=?").get(
      id,
    );
    if (row && this.hosts.has(Number(row.slot))) return Number(row.port);
  }

  private room(row: Row) {
    return join(this.root, "room-" + row.slot);
  }

  private files(slot: number) {
    return join(this.root, "files-" + slot);
  }

  private async start(row: Row) {
    const imported = this.db.prepare(
      "SELECT base FROM launch_imports WHERE slot=?",
    ).get(row.slot);
    if (!imported) {
      Deno.mkdirSync(this.files(row.slot), { recursive: true, mode: 0o700 });
    }
    const room = this.room(row);
    const pin = join(room, "uuid-graph");
    if (row.id && Deno.readTextFileSync(pin) !== row.id) {
      throw Error("Graph identity mismatch");
    }
    if (!this.hosts.has(row.slot)) {
      if (imported) {
        for (const path of [room, this.files(row.slot)]) {
          if (!Deno.lstatSync(path).isDirectory) {
            throw Error("Invalid import directory");
          }
        }
        if (!Deno.lstatSync(join(room, "coordination.rbel.md")).isFile) {
          throw Error("Missing coordination policy");
        }
      }
      const files = this.files(row.slot);
      const env = {
        TEAMWORKLOOP_INVITE_HOST: bind,
        TEAMWORKLOOP_CODEX_WORKSPACE: files,
        TEAMWORKLOOP_UUID_REFS: "1",
      };
      const host = imported
        ? await startHost(bind, row.port, ["existing"], {
          ...env,
          TEAMWORKLOOP_EXISTING: JSON.stringify({
            room: Deno.realPathSync(room),
            files: Deno.realPathSync(files),
            base: imported.base,
            database: "launch-v4.sqlite",
            port: row.port,
          }),
        }, "replay")
        : await startHost(bind, row.port, [
          "host",
          room,
          "--bind",
          bind,
          "--port",
          String(row.port),
        ], env);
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

  private snapshot(row: Row, key: string) {
    const lifecycle = this.db.prepare(
      "SELECT action,request FROM lifecycle WHERE slot=? ORDER BY seq",
    ).all(row.slot) as Registration["lifecycle"];
    if (this.hosts.has(row.slot) || lifecycle.at(-1)?.action !== stop) {
      throw Error("Stop graph before snapshot");
    }
    const { id, owner, port, request } = row;
    save(
      bundle(this.root, id!, key),
      this.room(row),
      this.files(row.slot),
      key,
      {
        id: id!,
        owner,
        port,
        request,
        lifecycle,
        organization: this.db.prepare(
          "SELECT name,resources FROM organizations WHERE slot=?",
        ).get(row.slot) as Registration["organization"],
      },
    );
  }

  private importGraph(
    path: string,
    backup: NonNullable<ReturnType<typeof ownedBackup>>,
  ) {
    if (this.db.prepare("SELECT 1 FROM rooms LIMIT 1").get()) {
      throw Error("Restore requires an empty registry");
    }
    const { owner, request, port, id, lifecycle } = backup.registration;
    const row = { slot: 1, owner, request, port, id };
    recover(path, this.room(row), this.files(row.slot), backup, () => {
      if (lifecycle.at(-1)?.action !== stop) {
        throw Error("Expected stopped graph");
      }
      this.db.exec("BEGIN");
      try {
        this.db.prepare(
          "INSERT INTO rooms(slot,owner,request,port,id) VALUES (?,?,?,?,?)",
        )
          .run(row.slot, owner, request, port, id);
        const org = backup.registration.organization;
        if (org) {
          this.db.prepare(
            "INSERT INTO organizations(slot,name,resources) VALUES (?,?,?)",
          )
            .run(row.slot, org.name, org.resources);
        }
        const receipt = this.db.prepare(
          "INSERT INTO lifecycle(slot,action,request) VALUES (?,?,?)",
        );
        for (const item of lifecycle) {
          receipt.run(row.slot, item.action, item.request);
        }
        this.db.exec("COMMIT");
      } catch (e) {
        this.db.exec("ROLLBACK");
        throw e;
      }
    });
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
        ![create, list, start, stop, snapshot, restore].includes(action) ||
        ((action === snapshot || action === restore) &&
          !/^[a-zA-Z0-9_-]{1,100}$/.test(requestId)) ||
        (action !== create && request.pack !== undefined) ||
        (action === create &&
          (Object.keys(request).some((k) =>
            !["action", "requestId", "pack", "name"].includes(k)
          ) ||
            !["playground", "coworker-labs"].includes(pack) ||
            typeof name !== "string" || !/^[a-zA-Z., ]{1,64}$/.test(name))) ||
        ((action === start || action === stop || action === snapshot ||
            action === restore)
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
      const path = action === restore
        ? bundle(this.root, graphRef!, requestId)
        : undefined;
      const backup = path && grants.includes(restore)
        ? ownedBackup(path, graphRef!, requestId, principal)
        : undefined;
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
          Number(!!target && grants.includes(snapshot)),
          Number(!!backup),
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
            op === "restore" && action === restore && principal === data &&
            backup && path && key === backup.registration.id
          ) {
            this.importGraph(path, backup);
            await send([
              backup.registration.organization?.name ?? "Playground",
              graphRef,
            ]);
          } else if (
            ((op === "snapshot" && action === snapshot) ||
              (op === "start" && action === start) ||
              (op === "stop" && action === stop)) &&
            principal === data && target && key === target.id
          ) {
            if (action === snapshot) this.snapshot(target, requestId);
            else await this.change(target, action, requestId);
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
            if (!existing) {
              // Never adopt files left by an interrupted import as a new owner's room.
              const slot = Number(
                this.db.prepare(
                  "SELECT coalesce(max(slot),0)+1 AS next FROM rooms",
                ).get()!.next,
              );
              for (const name of ["room-" + slot, "files-" + slot]) {
                try {
                  Deno.lstatSync(join(this.root, name));
                } catch (e) {
                  if (e instanceof Deno.errors.NotFound) continue;
                  throw e;
                }
                throw Error("Room path already exists");
              }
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
      } catch (error) {
        // On host refusal the one-shot executor may still be waiting for a
        // result. End it before closing stdin so it cannot parse EOF as data.
        try {
          child.kill();
        } catch { /* already exited */ }
        throw error;
      } finally {
        await writer.close().catch(() => {});
        await child.status;
      }
    });
  }

  async close() {
    this.closed = true;
    this.views.close();
    await this.tail;
    await Promise.all(Array.from(this.hosts.values(), (host) => host.stop()));
    this.db.close();
    this.lock.close();
  }
}
