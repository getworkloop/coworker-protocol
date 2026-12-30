import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { wasm } from "./fixture.ts";
import { RBel } from "./mod.ts";
import { type SandboxProgram, sandboxRunner } from "./sandbox.ts";

const library = readFileSync(
  new URL("../../sandbox.rbel.md", import.meta.url),
  "utf8",
);

test("reuse a description and inspect stored results after closing fresh children", async () => {
  const args: [string] = ['é"()'];
  const echo: SandboxProgram = {
    inputs: new Map([["sample", args]]),
    sources: new Map([[
      "child.rbel.md",
      "```rbel code\n(namespace nil) (set count 0)\n```\n",
    ]]),
    receiver:
      '(fn (x) (do (set count (+ count 1)) (if (= count 1) (rbel/capability "echo" x) "leaked")))',
    grants: new Map([["echo", (x) => x]]),
  };
  const run = sandboxRunner(wasm, new Map([["echo", echo]]), {
    launches: 2,
    maxBytes: 10,
  });
  args[0] = "changed";
  const parent = await RBel.create(wasm, {
    sources: new Map([["sandbox.rbel.md", library]]),
    capabilities: { "sandbox/run": run },
  });
  try {
    await parent.load("sandbox.rbel.md");
    await parent.eval(
      '(do (set count 77) (set spec (sandbox/new "sample" (list "echo") 5)) 1)',
    );
    await parent.eval('(do (set saved (sandbox/run spec "echo")) 1)');
    assert.deepEqual(
      await parent.evalList('(sandbox/inspect (sandbox/run spec "echo"))'),
      ["ok", 'é"()'],
    );
    assert.deepEqual(await parent.evalList("(sandbox/inspect saved)"), [
      "ok",
      'é"()',
    ]);
    assert.deepEqual(
      await parent.evalList('(sandbox/inspect (sandbox/run spec "echo"))'),
      ["limit", "launches"],
    );
    assert.equal(await parent.eval("count"), 77);
  } finally {
    await parent.close();
  }
});

test("host enforces registration and quotas even on direct requests", async () => {
  const inputs = new Map([["id", ["é"] as const]]);
  const run = sandboxRunner(
    wasm,
    new Map([
      ["echo", { inputs, receiver: "(fn (x) x)" }],
      ["bad", { inputs, receiver: "(fn (x) (unknown-function x))" }],
      ["probe", {
        inputs,
        receiver: '(fn (x) (rbel/capability "has-capability" "sandbox/run"))',
      }],
    ]),
    { launches: 3, maxBytes: 8 },
  );
  assert.deepEqual(await run("echo"), ["denied", "request"]);
  assert.deepEqual(await run(["other", "id", "8"]), ["denied", "program"]);
  assert.deepEqual(await run(["echo", "other", "8"]), [
    "missing-input",
    "other",
  ]);
  assert.deepEqual(await run(["echo", "id", "8", "publish"]), [
    "denied",
    "grant",
  ]);
  assert.deepEqual(await run(["echo", "id", "9"]), ["limit", "bytes"]);
  assert.deepEqual(await run(["bad", "id", "8"]), ["failed", "evaluation"]);
  assert.deepEqual(await run(["echo", "id", "1"]), ["limit", "bytes"]);
  assert.deepEqual(await run(["probe", "id", "8"]), ["ok", "missing"]);
  assert.deepEqual(await run(["echo", "id", "8"]), ["limit", "launches"]);
});

test("grant selection is local to each launch", async () => {
  const run = sandboxRunner(
    wasm,
    new Map([["read", {
      inputs: new Map([["sample", ["hello"] as const]]),
      grants: new Map([["echo", (value: unknown) => value]]),
      receiver: '(fn (x) (rbel/capability "has-capability" "echo"))',
    }]]),
    { launches: 2, maxBytes: 16 },
  );
  assert.deepEqual(await run(["read", "sample", "16", "echo"]), [
    "ok",
    "available",
  ]);
  assert.deepEqual(await run(["read", "sample", "16"]), ["ok", "missing"]);
});

test("a child inherits neither the parent's callback nor its launcher", async () => {
  const probe: SandboxProgram = {
    inputs: new Map([["callback", ["publish"]], ["launcher", ["sandbox/run"]]]),
    receiver: '(fn (name) (rbel/capability "has-capability" name))',
  };
  const run = sandboxRunner(wasm, new Map([["probe", probe]]), {
    launches: 2,
    maxBytes: 16,
  });
  const parent = await RBel.create(wasm, {
    sources: new Map([["sandbox.rbel.md", library]]),
    capabilities: { "sandbox/run": run, publish: () => "published" },
  });
  try {
    await parent.load("sandbox.rbel.md");
    assert.equal(
      await parent.eval('(rbel/capability "has-capability" "publish")'),
      "available",
    );
    for (const input of ["callback", "launcher"]) {
      assert.deepEqual(
        await parent.evalList(
          `(sandbox/inspect (sandbox/run (sandbox/new "${input}" nil 16) "probe"))`,
        ),
        ["ok", "missing"],
      );
    }
  } finally {
    await parent.close();
  }
});
