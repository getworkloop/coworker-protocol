import assert from "node:assert/strict";
import { DatabaseSync } from "node:sqlite";
import { existingGraph, inventory } from "./existing_graph.ts";

Deno.test("existing graph requires distinct paths, saved identity and a populated matching log", () => {
  const root = Deno.realPathSync(Deno.makeTempDirSync());
  try {
    const room = root + "/room",
      files = root + "/files",
      config = root + "/host.json";
    Deno.mkdirSync(room, { mode: 0o700 });
    Deno.mkdirSync(files);
    const base = "cwp://com.teamworkloop.graphs/graphs/trial";
    const database = "launch.sqlite";
    const dbPath = room + "/" + database;
    const load = (workspace: string) => {
      Deno.writeTextFileSync(
        config,
        JSON.stringify({ room, files: workspace, base, database, port: 15000 }),
        { mode: 0o600 },
      );
      return existingGraph(Deno.readTextFileSync(config));
    };
    assert.throws(() => load(room), /Separate/);
    Deno.symlinkSync(files, root + "/alias");
    assert.throws(() => load(root + "/alias"), /canonical/);
    const graph = load(files);
    assert.throws(() => graph.checkIdentity(), Deno.errors.NotFound);
    Deno.writeTextFileSync(room + "/graph-base", base + "\n");
    graph.checkIdentity();
    assert.throws(() => inventory([config, config], root), /Duplicate/);
    assert.throws(
      () => inventory([config], root + "/missing"),
      Deno.errors.NotFound,
    );
    assert.throws(() => inventory([config], config), /existing Codex/);
    assert.throws(() => inventory([config], files), /outside workspaces/);
    const exposed = files + "/host.json";
    Deno.copyFileSync(config, exposed);
    assert.throws(() => inventory([exposed], root), /outside workspaces/);
    Deno.chmodSync(room, 0o755);
    assert.throws(() => inventory([config], root), /private room/);
    Deno.chmodSync(room, 0o700);
    const other = root + "/other.json";
    Deno.writeTextFileSync(
      other,
      JSON.stringify({ ...graph, port: 15001, base: base + "2" }),
      { mode: 0o600 },
    );
    assert.throws(() => inventory([config, other], root), /Overlapping/);
    assert.throws(() => graph.checkStore(dbPath), Deno.errors.NotFound);
    assert.throws(() => Deno.statSync(dbPath), Deno.errors.NotFound);
    assert.throws(
      () => graph.checkStore(room + "/launch-v3.sqlite"),
      /Unexpected/,
    );
    const db = new DatabaseSync(dbPath);
    try {
      db.exec("CREATE TABLE log(position INTEGER PRIMARY KEY)");
      assert.throws(() => graph.checkStore(dbPath), /Empty/);
      db.exec("INSERT INTO log VALUES (1)");
      graph.checkStore(dbPath);
    } finally {
      db.close();
    }
  } finally {
    Deno.removeSync(root, { recursive: true });
  }
});
