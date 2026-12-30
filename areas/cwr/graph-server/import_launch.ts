// Operator only. Never accept a database path or a principal from Desktop.
import { DatabaseSync } from "node:sqlite";
import { join } from "node:path";
import { createHash, randomBytes } from "node:crypto";
import { graphBase } from "../../../projects/teamworkloop/graph_base.ts";

import { isUuidRef } from "../../../projects/teamworkloop/uuid_refs.ts";

export type LaunchImport = {
  source: string;
  id: string;
  owner: string;
  head: number;
  sha256: string;
};

const store = "launch-v4.sqlite";
const policy = "coordination.rbel.md";
const members = ["randall", "dan", "justin", "jose"];

function checkFile(path: string) {
  const stat = Deno.lstatSync(path);
  if (
    !stat.isFile || !stat.size || stat.nlink !== 1 || stat.uid !== Deno.uid() ||
    stat.mode! & 0o077
  ) throw Error("Expected private regular file");
}

function inspect(room: string, id: string, head: number) {
  const db = new DatabaseSync(join(room, store), { readOnly: true });
  try {
    const identity = db.prepare(
      "SELECT root,base,through,version FROM uuid_identity WHERE singleton=1",
    ).get();
    db.prepare("SELECT collection,local_key,id FROM uuid_claims LIMIT 1").get();
    const log = db.prepare(
      "SELECT min(position) lo,max(position) hi,count(*) n FROM log",
    ).get()!;
    const header = db.prepare("SELECT entry FROM log WHERE position=1").get()
      ?.entry;
    if (
      db.prepare("PRAGMA integrity_check").get()?.integrity_check !== "ok" ||
      identity?.root !== id || identity.version !== 1 ||
      typeof identity.base !== "string" ||
      !identity.base ||
      !Number.isSafeInteger(identity.through) || Number(identity.through) < 0 ||
      Number(identity.through) > head || log.lo !== 1 || log.n !== head ||
      log.hi !== head ||
      JSON.stringify(JSON.parse(String(header))) !==
        JSON.stringify([
          "list",
          ["symbol", "cwr-log-v1"],
          ["symbol", "launch"],
          "launch-v4-coordination-v1",
        ])
    ) throw Error("Unexpected launch identity, profile or history");
    for (
      const row of db.prepare("SELECT hash,content FROM attachments").iterate()
    ) {
      if (
        createHash("sha256").update(row.content as Uint8Array).digest("hex") !==
          row.hash
      ) throw Error("Attachment mismatch");
    }
    return identity.base;
  } finally {
    db.close();
  }
}

export function installLaunch(
  db: DatabaseSync,
  root: string,
  firstPort: number,
  input: LaunchImport,
) {
  const { source, id, owner, head, sha256 } = input;
  const stat = Deno.lstatSync(source);
  const [parent, member, ...extra] = owner.split("/members/");
  if (
    !stat.isDirectory || stat.uid !== Deno.uid() || stat.mode! & 0o077 ||
    !isUuidRef(id) || !isUuidRef(parent) || parent === id || extra.length ||
    !member || !/^[a-z0-9_-]{1,64}$/.test(member) ||
    !Number.isSafeInteger(head) || head < 1
  ) throw Error("Invalid launch import");
  // An exported SQLite backup only. Never copy the main file out of a live WAL set.
  const entries = Array.from(Deno.readDirSync(source), (e) => e.name).sort();
  if (entries.join("/") !== [policy, store].join("/")) {
    throw Error("Expected only a backup and coordination policy");
  }
  for (const name of entries) checkFile(join(source, name));
  if (db.prepare("SELECT 1 FROM rooms WHERE id=?").get(id)) {
    throw Error("Already registered");
  }
  const { slot, port } = db.prepare(
    "SELECT coalesce(max(slot),0)+1 slot,coalesce(max(port)+1,?) port FROM rooms",
  ).get(firstPort)!;
  const room = join(root, "room-" + slot);
  const files = join(root, "files-" + slot);
  const created: string[] = [];
  try {
    for (const dir of [room, files]) {
      Deno.mkdirSync(dir, { mode: 0o700 });
      created.push(dir);
    }
    for (const name of entries) {
      Deno.copyFileSync(join(source, name), join(room, name));
    }
    const digest = createHash("sha256");
    using file = Deno.openSync(join(room, store));
    const buf = new Uint8Array(65536);
    for (;;) {
      const n = file.readSync(buf);
      if (n === null) break;
      digest.update(buf.subarray(0, n));
    }
    if (digest.digest("hex") !== sha256) throw Error("Backup digest mismatch");
    const base = graphBase(room, inspect(room, id, head))!;
    const write = (name: string, text: string) =>
      Deno.writeTextFileSync(join(room, name), text, {
        mode: 0o600,
        createNew: true,
      });
    write("uuid-graph", id);
    const ssl = new Deno.Command("openssl", {
      args: [
        "req",
        "-x509",
        "-newkey",
        "rsa:2048",
        "-nodes",
        "-days",
        "30",
        "-subj",
        "/CN=launch.local",
        "-addext",
        "basicConstraints=critical,CA:FALSE",
        "-addext",
        "subjectAltName=DNS:launch.local",
        "-keyout",
        join(room, "host.key"),
        "-out",
        join(room, "host.pem"),
      ],
    }).outputSync();
    if (!ssl.success) throw Error("Could not issue local host certificate");
    const cert = Deno.readTextFileSync(join(room, "host.pem"));
    for (const name of members) {
      write(
        name + ".invite",
        JSON.stringify({
          host: "127.0.0.1",
          port,
          cert,
          token: randomBytes(32).toString("hex"),
        }),
      );
    }
    db.exec("BEGIN IMMEDIATE");
    try {
      db.prepare(
        "INSERT INTO rooms(slot,owner,request,port,id) VALUES (?,?,?,?,?)",
      ).run(slot, owner, crypto.randomUUID(), port, id);
      db.prepare(
        "INSERT INTO organizations(slot,name,resources) VALUES (?,?,?)",
      ).run(slot, "TeamWorkloop", "[]");
      db.prepare("INSERT INTO launch_imports(slot,base) VALUES(?,?)").run(
        slot,
        base,
      );
      db.prepare("INSERT INTO lifecycle(slot,action,request) VALUES (?,?,?)")
        .run(slot, "@graph_server--stop--graph", crypto.randomUUID());
      db.exec("COMMIT");
    } catch (e) {
      db.exec("ROLLBACK");
      throw e;
    }
    return { slot, port, id };
  } catch (e) {
    for (const dir of created) Deno.removeSync(dir, { recursive: true });
    throw e;
  }
}
