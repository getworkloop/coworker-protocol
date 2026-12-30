// Exercise CWR directly, including stale writes that HTTP would reject first.
import { spawnSync } from "node:child_process";
import assert from "node:assert/strict";
import { mkdirSync, writeFileSync } from "node:fs";
const commands = [
  ["2", "approve", "forged"],
  ["0", "approve", "x".repeat(281)],
  ["0", "approve", "Review first"],
  ["1", "decline", "stale"],
];
const { status, stdout, stderr } = spawnSync(process.env.METAL_RBEL || "coworkers/bin/rbel", [
  "projects/metal/pack.rbel.md",
], {
  env: {
    ...process.env,
    RBEL_SNAPSHOT_WORKERS: "0",
    PATH: process.env.PATH +
      ":/nix/store/7140hfasdvg5w7r26004bcdjpjbsybnw-rust-minimal-1.100.0/bin",
    XDG_CACHE_HOME: process.cwd() + "/tmp",
    RBEL_BUILD_MODE: "planner",
  },
  input: commands.map((c) => JSON.stringify(c) + "\n").join(""),
  encoding: "utf8",
  timeout: 240000,
});
assert.equal(status, 0, stderr);
const lines = stdout.trim().split("\n").filter((l) => l !== "nil");
const log = [];
function take(expected) {
  const result = lines.shift();
  assert.equal(result, expected);
  const pages = lines.splice(0, 3).map((l) => JSON.parse(l));
  assert.equal(pages.length, 3);
  assert.deepEqual(pages[0], pages[1]);
  const count = pages[0].find(([kind]) => kind === "number")[1];
  const work =
    pages[0].find(([kind, , key]) =>
      kind === "line" && key === "Prepare renewal offer"
    )[1];
  log.push({ result, count, work });
  return pages;
}
const initial = take("ready");
assert.deepEqual(take("permission-denied"), initial);
assert.deepEqual(take("invalid-input"), initial);
const queued = take("progress");
assert.equal(log.at(-1).work, "queued");
const resolved = take("ok");
assert.equal(log.at(-1).work, "prepared");
assert.equal(log.at(-1).count, "4");
assert.deepEqual(take("invalid-transition"), resolved);
assert.equal(lines.length, 0);
console.table(log);
mkdirSync("projects/metal/evidence", { recursive: true });
writeFileSync(
  "projects/metal/evidence/graph.json",
  JSON.stringify(log, null, 2) + "\n",
);
