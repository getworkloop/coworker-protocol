import assert from "node:assert/strict";
import { DatabaseSync } from "node:sqlite";
import { createHash, X509Certificate } from "node:crypto";
import { GraphServer, stop } from "./server.ts";

Deno.test("operator imports one stopped launch alongside a registered room", async () => {
  const dir = Deno.makeTempDirSync(),
    root = dir + "/manager",
    source = dir + "/source",
    path = source + "/launch-v4.sqlite";
  try {
    for (const name of [root, source]) Deno.mkdirSync(name, { mode: 0o700 });
    const id = "cwp://11111111-1111-7111-8111-111111111111";
    const base = "cwp://com.example.graphs/graphs/team";
    const db = new DatabaseSync(path);
    db.exec(
      "CREATE TABLE uuid_identity(singleton,root,base,through,version);CREATE TABLE uuid_claims(collection,local_key,id);CREATE TABLE log(position INTEGER PRIMARY KEY,entry);CREATE TABLE attachments(hash,content)",
    );
    db.prepare("INSERT INTO uuid_identity VALUES(1,?,?,1,1)").run(id, base);
    db.prepare("INSERT INTO log VALUES(1,?)").run(
      JSON.stringify([
        "list",
        ["symbol", "cwr-log-v1"],
        ["symbol", "launch"],
        "launch-v4-coordination-v1",
      ]),
    );
    db.close();
    Deno.chmodSync(path, 0o600);
    Deno.writeTextFileSync(source + "/coordination.rbel.md", "# test", {
      mode: 0o600,
    });
    const digest = () =>
      createHash("sha256").update(Deno.readFileSync(path)).digest("hex");
    const input = {
      source,
      id,
      owner: "cwp://22222222-1111-7111-8111-111111111111/members/randall",
      head: 1,
      sha256: digest(),
    };
    let server = new GraphServer(root, 25000);
    try {
      const registry = new DatabaseSync(root + "/registry.sqlite");
      registry.exec(
        "INSERT INTO rooms VALUES(1,'someone','first',25000,'other')",
      );
      registry.prepare(
        "INSERT INTO lifecycle(slot,action,request) VALUES(1,?,'stop')",
      ).run(stop);
      registry.close();
      assert.throws(() => new GraphServer(root, 25000), /already running/);
      await assert.rejects(
        server.importLaunch({ ...input, owner: "randall" }),
        /Invalid launch/,
      );
      Deno.renameSync(path, root + "/outside");
      Deno.symlinkSync(root + "/outside", path);
      await assert.rejects(server.importLaunch(input), /regular file/);
      Deno.removeSync(path);
      Deno.renameSync(root + "/outside", path);
      const broken = new DatabaseSync(path);
      broken.exec("INSERT INTO attachments VALUES('wrong',X'01')");
      await assert.rejects(
        server.importLaunch({ ...input, sha256: digest() }),
        /Attachment mismatch/,
      );
      broken.exec("DELETE FROM attachments");
      broken.close();
      input.sha256 = digest();
      await assert.rejects(
        server.importLaunch({ ...input, head: 2 }),
        /history/,
      );
      await assert.rejects(
        server.importLaunch({ ...input, id: id.replace("1111", "2222") }),
        /identity/,
      );
      await assert.rejects(
        server.importLaunch({ ...input, sha256: "wrong" }),
        /digest/,
      );
      Deno.writeTextFileSync(source + "/launch-v4.sqlite-wal", "pending");
      await assert.rejects(server.importLaunch(input), /only a backup/);
      Deno.removeSync(source + "/launch-v4.sqlite-wal");
      Deno.mkdirSync(root + "/files-2");
      await assert.rejects(
        server.importLaunch(input),
        Deno.errors.AlreadyExists,
      );
      Deno.removeSync(root + "/files-2");
      assert.deepEqual(await server.importLaunch(input), {
        slot: 2,
        port: 25001,
        id,
      });
      await assert.rejects(server.importLaunch(input), /Already registered/);
      assert.equal(digest(), input.sha256);
      await server.close();
      server = new GraphServer(root, 25000);
      await server.restore();
      assert.equal(server.activePort(id), undefined);
      const room = root + "/room-2";
      assert.equal(Deno.readTextFileSync(room + "/uuid-graph"), id);
      assert.equal(Deno.readTextFileSync(room + "/graph-base").trim(), base);
      const cert = new X509Certificate(Deno.readFileSync(room + "/host.pem"));
      assert(!cert.ca);
      assert.equal(cert.checkHost("launch.local"), "launch.local");
      const tokens = new Set(
        ["randall", "dan", "justin", "jose"].map((name) => {
          const p = room + "/" + name + ".invite";
          assert.equal(Deno.statSync(p).mode! & 0o077, 0);
          return JSON.parse(Deno.readTextFileSync(p)).token;
        }),
      );
      assert.equal(tokens.size, 4);
      const saved = new DatabaseSync(root + "/registry.sqlite", {
        readOnly: true,
      });
      assert.deepEqual(
        saved.prepare("SELECT id FROM rooms ORDER BY slot").all().map((x) =>
          x.id
        ),
        ["other", id],
      );
      saved.close();
    } finally {
      await server.close();
    }
  } finally {
    Deno.removeSync(dir, { recursive: true });
  }
});
