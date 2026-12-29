import assert from "node:assert/strict";
import { DatabaseSync } from "node:sqlite";
import { UuidRefs } from "./uuid_refs.ts";

const base = "cwp://com.example/graphs/g7";
const root = "cwp://01940000-0000-7000-8000-000000000001";
const branch = root + "/conversations/01940000-0000-7000-8000-000000000004";
const message = root + "/messages/01940000-0000-7000-8000-000000000003";
const fixture = [
  {
    collection: "conversations",
    key: 1887,
    ref: root + "/conversations/01940000-0000-7000-8000-000000000002",
  },
  { collection: "messages", key: 3087, ref: message },
  { collection: "conversations", key: 3099, ref: branch },
];
function room(test: (path: string) => void) {
  const dir = Deno.makeTempDirSync();
  try {
    test(dir);
  } finally {
    Deno.removeSync(dir, { recursive: true });
  }
}
function count(dir: string) {
  const db = new DatabaseSync(dir + "/launch.sqlite", { readOnly: true });
  try {
    return db.prepare("SELECT count(*) AS n FROM uuid_claims").get()?.n;
  } finally {
    db.close();
  }
}

Deno.test("fixture, verified aliases and strict non-allocating lookups", () =>
  room((dir) => {
    using refs = UuidRefs.migrate(dir, base, fixture, root);
    refs.backfill(fixture);
    for (const { collection, key, ref } of fixture) {
      const canonical = "cwp://" + ref.split("/").at(-1);
      assert.equal(refs.ref(collection, key), canonical);
      assert.equal(refs.lookup(collection, canonical), key);
      refs.backfill([{ collection, key, ref: canonical }]);
      assert.equal(refs.lookup(collection, ref), key);
      assert.equal(
        refs.lookup(collection, base + "/" + collection + "/" + key),
        key,
      );
    }
    for (
      const invalid of [
        message.replace("0001/", "0009/"),
        branch,
        message + "?x",
        message + "#x",
        message + "/",
        message + "\n",
        message.replace("/messages/", "@1/messages/"),
        message.replace("messages", "%6dessages"),
        message.toUpperCase(),
        base + "/messages/03087",
        base + "/messages/9999",
        base + "/messages/3087#",
        "3087",
      ]
    ) assert.equal(refs.lookup("messages", invalid), undefined);
    assert.equal(
      refs.lookup(
        "conversations",
        message.replace("messages", "conversations"),
      ),
      undefined,
    );
    assert.equal(count(dir), 3);
    for (
      const bad of [
        branch,
        message.replace("-7000", "-4000"),
        message.replace("-8000", "-c000"),
        message.replace("0001/", "0009/"),
        root + "/messages/" + root.slice(6),
      ]
    ) {
      assert.throws(() =>
        refs.backfill([{ collection: "messages", key: 4, ref: bad }])
      );
    }
    assert.throws(() =>
      refs.backfill([{
        collection: "conversations",
        key: 7,
        ref: message.replace("messages", "conversations"),
      }])
    );
    assert.throws(() =>
      refs.backfill([{ collection: "messages", key: 8 }, {
        collection: "messages",
        key: 3087,
        ref: message.replace(/3$/, "9"),
      }])
    );
    assert.equal(count(dir), 3);
  }));

Deno.test("typed durable keys, move, promotion and graph mismatch", () =>
  room((dir) => {
    const path = dir + "/room";
    Deno.mkdirSync(path);
    const refs = UuidRefs.open(path, base);
    const graph = refs.graphRef;
    assert.match(
      graph,
      /^cwp:\/\/[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/,
    );
    const keys = [
      8,
      "8",
      crypto.randomUUID(),
      JSON.stringify(["provider", 8, 1]),
    ];
    const ids = keys.map((k) => refs.ref("messages", k));
    assert.equal(new Set(ids).size, keys.length);
    assert.notEqual(
      refs.ref("invocations", 8).split("/").pop(),
      ids[0].split("/").pop(),
    );
    refs.close();
    const moved = dir + "/moved";
    Deno.renameSync(path, moved);
    Deno.copyFileSync(moved + "/launch.sqlite", moved + "/launch-v3.sqlite");
    assert.throws(() => UuidRefs.open(moved, base + "x"), /binding/);
    assert.throws(() => UuidRefs.migrate(moved, base, [], root), /binding/);
    {
      using next = UuidRefs.open(moved, base);
      assert.equal(next.graphRef, graph);
      for (const [i, k] of keys.entries()) {
        assert.equal(next.ref("messages", k), ids[i]);
        assert.equal(next.lookup("messages", ids[i]), k);
      }
    }
    Deno.writeTextFileSync(moved + "/uuid-graph", root);
    assert.throws(() => UuidRefs.open(moved, base), /binding/);
    Deno.removeSync(moved + "/launch-v3.sqlite");
    Deno.removeSync(moved + "/launch.sqlite");
    assert.throws(() => UuidRefs.open(moved, base), /Missing/);
  }));

Deno.test("crash rolls back partial import and preserves committed refs", () =>
  room((dir) => {
    const module = new URL("./uuid_refs.ts", import.meta.url).href;
    const child = new Deno.Command(Deno.execPath(), {
      args: [
        "eval",
        `
 import {UuidRefs} from ${JSON.stringify(module)};
 const refs=UuidRefs.open(${JSON.stringify(dir)});
 console.log(refs.ref("messages",4));
 refs.backfill((function*(){
   for(let key=5;key<500;key++) yield {collection:"messages",key};
   Deno.kill(Deno.pid,"SIGKILL");
 })());
 `,
      ],
    }).outputSync();
    assert.equal(child.signal, "SIGKILL");
    const published = new TextDecoder().decode(child.stdout).trim();
    // Recover the window after database commit but before publishing the pin.
    Deno.removeSync(dir + "/uuid-graph");
    using refs = UuidRefs.open(dir);
    assert.equal(refs.ref("messages", 4), published);
    assert.equal(count(dir), 1);
    assert.equal(Deno.readTextFileSync(dir + "/uuid-graph"), refs.graphRef);
    refs.backfill([{ collection: "messages", key: 5 }]);
    assert.equal(count(dir), 2);
  }));

Deno.test("interrupted first migration retries cleanly, lost registry fails closed", () =>
  room((dir) => {
    const module = new URL("./uuid_refs.ts", import.meta.url).href;
    const killed = new Deno.Command(Deno.execPath(), {
      args: [
        "eval",
        `
   import {UuidRefs} from ${JSON.stringify(module)};
   UuidRefs.migrate(${JSON.stringify(dir)},undefined,(function*(){
     yield {collection:"messages",key:1};
     Deno.kill(Deno.pid,"SIGKILL");
   })());
 `,
      ],
    }).outputSync();
    assert.equal(killed.signal, "SIGKILL");
    {
      using refs = UuidRefs.open(dir);
      assert.equal(count(dir), 0);
      refs.ref("messages", 1);
    }
    const db = new DatabaseSync(dir + "/launch.sqlite");
    db.exec("DROP TABLE uuid_claims");
    db.close();
    assert.throws(() => UuidRefs.open(dir), /binding/);
  }));

Deno.test("registry survives retries from independent SQLite connections", () =>
  room((dir) => {
    using one = UuidRefs.open(dir);
    using two = UuidRefs.open(dir);
    assert.equal(one.graphRef, two.graphRef);
    const key = JSON.stringify(["producer", "event", 1]);
    const ref = one.ref("messages", key);
    assert.equal(two.ref("messages", key), ref);
    assert.equal(two.lookup("messages", ref), key);
    assert.equal(one.lookup("messages", base + "/messages/1"), undefined);
    assert.equal(count(dir), 1);
  }));

Deno.test("validate the selected store before adoption and allow a first saved alias", () =>
  room((dir) => {
    const path = dir + "/launch.sqlite";
    assert.throws(
      () => UuidRefs.host(dir, dir + "/other.sqlite"),
      /Unexpected graph store/,
    );
    assert.deepEqual([...Deno.readDirSync(dir)], []);
    const first = UuidRefs.host(dir, path);
    const graph = first.graphRef;
    const original = first.ref("messages", 8);
    first.close();
    Deno.writeTextFileSync(dir + "/graph-base", base + "\n");
    const named = UuidRefs.host(dir, path, base);
    assert.equal(named.graphRef, graph);
    assert.equal(named.lookup("messages", base + "/messages/8"), 8);
    named.close();
    using restart = UuidRefs.host(dir, path, base);
    assert.equal(restart.ref("messages", 8), original);
    assert.throws(() => UuidRefs.host(dir, path, base + "x"), /mismatch/);
  }));

Deno.test("an objective and its contribution keep independent refs across restart", () =>
  room((dir) => {
    const first = UuidRefs.open(dir);
    const objective = first.ref("intents", "traceability");
    const contribution = first.ref("advances", "trial-to-traceability");
    const conversation = first.ref("conversations", "traceability");
    first.close();
    using next = UuidRefs.open(dir);
    assert.equal(next.ref("intents", "traceability"), objective);
    assert.equal(next.lookup("intents", objective), "traceability");
    assert.equal(
      next.lookup("advances", contribution),
      "trial-to-traceability",
    );
    assert.equal(next.lookup("intents", conversation), undefined);
    assert.equal(
      next.lookup("intents", contribution.replace("/advances/", "/intents/")),
      undefined,
    );
  }));
