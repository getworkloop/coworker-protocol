import { test } from "node:test";
import assert from "node:assert/strict";
import { sqliteLog } from "./log.ts";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
test("independent hosts follow committed records and reject stale appends", async () => {
  const dir = mkdtempSync(join(tmpdir(), "rbel-"));
  const path = join(dir, "log.sqlite");
  const a = sqliteLog(path), b = sqliteLog(path);
  try {
    assert.equal(await a(["read", "0"]), null);
    const waiting = a(["follow", "0"]);
    assert.equal(await b(["append", "0", "hello"]), "1");
    assert.deepEqual(await waiting, ["1", "hello"]);
    assert.equal(await a(["append", "0", "again"]), "stale");
    assert.equal(await b(["read", "1"]), null);
    await assert.rejects(async () => await a(["read", "-1"]));
  } finally {
    await a.close!();
    await b.close!();
    rmSync(dir, { recursive: true });
  }
});

test("Wasm reads a large SQLite entry without repeating the capability", async () => {
  const { wasm } = await import("./fixture.ts");
  const { RBel } = await import("./mod.ts");
  const log = sqliteLog(":memory:");
  const text = "x".repeat(1048576);
  await log(["append", "0", text]);
  let reads = 0;
  const vm = await RBel.create(wasm, {
    capabilities: {
      log: (input: unknown) => {
        reads++;
        return log(input);
      },
    },
  });
  try {
    assert.equal(
      await vm.eval(
        '(length (third (rbel/capability "log" (list \'array "read" "0"))))',
      ),
      text.length,
    );
    assert.equal(reads, 1);
  } finally {
    await vm.close();
    await log.close!();
  }
});
