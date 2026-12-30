import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { env } from "node:process";
import { homedir } from "node:os";
import { wasm } from "./fixture.ts";
import { RBel } from "./mod.ts";
import { sandboxEvaluator } from "./sandbox.ts";

const child = await WebAssembly.compile(
  readFileSync(
    env.RBEL_SANDBOX_WASM ?? homedir() + "/.cache/rbel/rbel-sandbox.wasm",
  ),
);
const limits = {
  launches: 12,
  maxInputBytes: 4096,
  maxBytes: 512,
  maxSteps: 1_000_000,
  maxMemoryPages: 1024,
  timeoutMs: 3000,
};
const library = readFileSync(
  new URL("../../sandbox.rbel.md", import.meta.url),
  "utf8",
);
async function fixture() {
  const parent = await RBel.create(wasm, {
    datums: true,
    sources: new Map([["sandbox.rbel.md", library]]),
    capabilities: { "sandbox/eval": sandboxEvaluator(child, limits) },
  });
  await parent.load("sandbox.rbel.md");
  return parent;
}

test("runtime forms use fresh evaluators, copied input and symbolic replies", async () => {
  const p = await fixture();
  try {
    // A cold Deno cache adds worker type checking to the first deadline.
    assert.deepEqual(
      await p.evalList(
        `(let box (sandbox/new '((memory-mb 64) (timeout-ms ${limits.timeoutMs})) nil)
  (sandbox/eval box '(map '(1 2 3) (fn (x) (* x x)))))`,
      ),
      ["ok", [1, 4, 9]],
    );
    await p.eval("(do (set box (sandbox/new nil nil)) (set local-name 9) 1)");
    assert.deepEqual(
      await p.evalList(
        "(sandbox/eval box '(do (set local-name 4) local-name))",
      ),
      ["ok", 4],
    );
    assert.equal(await p.eval("local-name"), 9);
    assert.deepEqual(await p.evalList("(sandbox/eval box '(+ 1 2))"), [
      "ok",
      3,
    ]);
    assert.equal(
      await p.eval(`(rbel/capability 'write-datum
    (sandbox/eval-with box '(fn (data) (list 'copied data)) '(set local-name 99)))`),
      "(ok (copied (set local-name 99)))",
    );
    assert.deepEqual(await p.evalList('(sandbox/eval box "(+ 1 2)")'), [
      "ok",
      "(+ 1 2)",
    ]);
    assert.deepEqual(
      await p.evalList(
        `(sandbox/eval box '(rbel/capability 'has-capability "sandbox/eval"))`,
      ),
      ["ok", "missing"],
    );
    assert.deepEqual(
      await p.evalList("(sandbox/eval (sandbox/new nil '(publish)) 'hello)"),
      ["denied", "grant"],
    );
    assert.deepEqual(
      await p.evalList(
        "(sandbox/eval (sandbox/new '((steps 0)) nil) '(+ 1 2))",
      ),
      ["limit", "steps"],
    );
  } finally {
    await p.close();
  }
});

test("the host checks limits independently of the RBel wrapper", async () => {
  assert.throws(() => sandboxEvaluator(wasm, limits), /Rebuild/);
  assert.throws(
    () => sandboxEvaluator(child, { ...limits, maxSteps: NaN }),
    /Invalid/,
  );
  const run = sandboxEvaluator(child, { ...limits, launches: 5, maxBytes: 8 });
  for (
    const field of [
      "(steps 1000001)",
      "(memory-mb 65)",
      "(timeout-ms 3001)",
      "(memory-mb 7)",
      "(grant read)",
      "(steps -1)",
    ]
  ) {
    assert.deepEqual(await run(["1", field]), ["denied", "limits"]);
  }
  assert.deepEqual(await run(["1", "(steps 1)", "(steps 1)"]), [
    "denied",
    "limits",
  ]);
  assert.deepEqual(await run(["x".repeat(4097)]), ["limit", "input"]);
  assert.deepEqual(await run(["1 2"]), ["failed", "evaluation"]);
  assert.deepEqual(await run(['"0123456789"']), ["limit", "bytes"]);
  assert.deepEqual(await run(["1", "(timeout-ms 0)"]), ["limit", "time"]);
  assert.deepEqual(await run(["(¦+¦ 2 3)", "(memory-mb 8)"]), [
    "limit",
    "memory",
  ]);
  assert.deepEqual(await run(["(¦+¦ 2 3)"]), ["datum", "5"]);
  assert.deepEqual(await run(["1"]), ["limit", "launches"]);
});

test("a parent generates alternate stopping rules from the same 010 counts", async () => {
  const parent = await fixture();
  try {
    // In 010, slot B won four of five AB pairs and all five BA pairs.
    // Hold those counts fixed while changing the minimum to trigger a stop.
    const answers = await parent.evalList(`(let wins '(4 5)
      (map '(4 5 4)
        (fn (threshold)
          (let rule (list 'fn '(counts)
                      (list 'if (list 'and
                                  (list '>= '(first counts) threshold)
                                  (list '>= '(second counts) threshold))
                        ''stop ''pass))
            (sandbox/eval-with (sandbox/new nil nil) rule wins)))))`);
    assert.deepEqual(answers, [["ok", "stop"], ["ok", "pass"], ["ok", "stop"]]);
  } finally {
    await parent.close();
  }
});

test("no shared globals or grant callbacks between forms", async () => {
  const parent = await fixture();
  try {
    await parent.eval("(do (set box (sandbox/new nil nil)) 1)");
    assert.deepEqual(
      await parent.evalList("(sandbox/eval box '(do (set marker 7) marker))"),
      ["ok", 7],
    );
    assert.deepEqual(await parent.evalList("(sandbox/eval box 'marker)"), [
      "failed",
      "evaluation",
    ]);
    assert.deepEqual(
      await parent.evalList(
        `(sandbox/eval box '(rbel/capability 'has-capability "publish"))`,
      ),
      ["ok", "missing"],
    );
    assert.deepEqual(await parent.evalList("(sandbox/eval box '(+ 3 4))"), [
      "ok",
      7,
    ]);
  } finally {
    await parent.close();
  }
});

test("a runner has one active child and closing it cancels that child", async () => {
  const run = sandboxEvaluator(child, limits);
  const pending = run(["1"]);
  assert.deepEqual(await run(["2"]), ["limit", "busy"]);
  await run.close!();
  assert.deepEqual(await pending, ["failed", "closed"]);
  assert.deepEqual(await run(["3"]), ["failed", "closed"]);
});

test("ordinary sessions do not gain a form evaluator", async () => {
  const parent = await RBel.create(wasm, {
    datums: true,
    sources: new Map([["sandbox.rbel.md", library]]),
    capabilities: {},
  });
  try {
    assert.equal(parent.evalDatum, undefined);
    await parent.load("sandbox.rbel.md");
    assert.deepEqual(
      await parent.evalList("(sandbox/eval (sandbox/new nil nil) '(+ 2 3))"),
      ["denied", "grant"],
    );
  } finally {
    await parent.close();
  }
  const withCallbacks = await RBel.create(child, {
    maxSteps: 10000,
    maxMemoryPages: 512,
    capabilities: { example: () => 1 },
  });
  try {
    assert.equal(withCallbacks.evalDatum, undefined);
  } finally {
    await withCallbacks.close();
  }
});

test("prepare reserves one fresh child and preserves launch and limit accounting", async () => {
  const run = sandboxEvaluator(child, { ...limits, launches: 4 });
  try {
    assert.equal(await run.prepare(), true);
    assert.equal(await run.prepare(), true);
    assert.deepEqual(await run(["1", "(steps 1000001)"]), ["denied", "limits"]);
    assert.deepEqual(await run(["(do (set marker 7) marker)"]), ["datum", "7"]);
    assert.equal(await run.prepare(), true);
    assert.deepEqual(await run(["marker"]), ["failed", "evaluation"]);
    assert.equal(await run.prepare(), true);
    assert.deepEqual(await run(["(¦+¦ 1 2)", "(steps 0)"]), ["limit", "steps"]);
    assert.equal(await run.prepare(), true);
    assert.deepEqual(await run(["1", "(timeout-ms 0)"]), ["limit", "time"]);
    assert.equal(await run.prepare(), false);
    assert.deepEqual(await run(["1"]), ["limit", "launches"]);
  } finally {
    await run.close();
  }
});

test("requests can interrupt preparation and close releases idle and starting workers", async () => {
  const run = sandboxEvaluator(child, limits);
  try {
    const preparing = run.prepare();
    const pending = run(["1"]);
    assert.equal(await preparing, false);
    assert.equal(await run.prepare(), false);
    assert.deepEqual(await pending, ["datum", "1"]);
    assert.equal(await run.prepare(), true);
    assert.deepEqual(await run(["1", "(memory-mb 8)"]), ["limit", "memory"]);
    assert.equal(await run.prepare(), true);
  } finally {
    await run.close();
  }
  assert.equal(await run.prepare(), false);
  const second = sandboxEvaluator(child, limits);
  const starting = second.prepare();
  await second.close();
  assert.equal(await starting, false);
});
