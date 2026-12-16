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
