import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { wasm } from "./fixture.ts";
import { RBel, StepLimitExceeded } from "./mod.ts";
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

test("step limits reject invalid budgets and stop before the first dispatch", async () => {
  const programs = new Map([["echo", {
    receiver: "(fn (x) x)",
    inputs: new Map([["sample", ["hello"] as const]]),
  }]]);
  for (
    const maxSteps of [-1, 0.1, NaN, Infinity, Number.MAX_SAFE_INTEGER + 1]
  ) {
    assert.throws(() =>
      sandboxRunner(wasm, programs, {
        launches: 1,
        maxBytes: 16,
        maxSteps,
      }), /Invalid sandbox limits/);
  }
  const run = sandboxRunner(wasm, programs, {
    launches: 1,
    maxBytes: 16,
    maxSteps: 0,
  });
  assert.deepEqual(await run(["echo", "sample", "16"]), ["limit", "steps"]);
  assert.deepEqual(await run(["echo", "sample", "16"]), ["limit", "launches"]);
});

test("the same dispatch boundary survives loads and async capability replies", async () => {
  const inputs = new Map([["sample", ["hello"] as const]]);
  const calls: unknown[] = [];
  const program: SandboxProgram = {
    inputs,
    sources: new Map([[
      "marker.rbel.md",
      "```rbel code\n(namespace nil) (set marker 42)\n```\n",
    ]]),
    grants: new Map([["mark", async (x) => {
      await Promise.resolve();
      calls.push(x);
      return x;
    }]]),
    receiver:
      '(fn (x) (do (rbel/capability "mark" x) (rbel/capability "mark" (to-text marker))))',
  };
  const programs = new Map([["two", program], ["echo", {
    inputs,
    receiver: "(fn (x) x)",
  }]]);
  const runner = (maxSteps: number) =>
    sandboxRunner(wasm, programs, {
      launches: 3,
      maxBytes: 16,
      maxSteps,
    });
  const request = ["two", "sample", "16", "mark"];
  // Calibrate to the built runtime so compiler changes can shift the cost.
  let low = 0, high = 1_000_000;
  while (low + 1 < high) {
    const mid = Math.floor((low + high) / 2);
    calls.length = 0;
    const reply = await runner(mid)(request);
    if (calls.length === 2) high = mid;
    else {
      assert.deepEqual(reply, ["limit", "steps"]);
      low = mid;
    }
  }
  const run = runner(low);
  for (let i = 0; i < 2; i++) {
    calls.length = 0;
    assert.deepEqual(await run(request), ["limit", "steps"]);
    assert.deepEqual(calls, ["hello"]);
  }
  assert.deepEqual(await run(["echo", "sample", "16"]), ["ok", "hello"]);
  calls.length = 0;
  await runner(high)(request);
  assert.deepEqual(calls, ["hello", "42"]);
  assert.deepEqual(await runner(1_000_000)(request), ["ok", "42"]);
});

test("a persistent session spends one budget across evaluations", async () => {
  const vm = await RBel.create(wasm, { capabilities: {}, maxSteps: 10_000 });
  try {
    const evaluate = () => vm.eval("(+ 1 2)");
    assert.equal(await evaluate(), 3);
    // Leave room for compiler changes without pinning the cost of addition.
    await assert.rejects(async () => {
      for (let i = 0; i < 100; i++) await evaluate();
    }, StepLimitExceeded);
    await assert.rejects(evaluate, StepLimitExceeded);
  } finally {
    await vm.close();
  }
});

test("deadline terminates a pending callback and discards its late reply", async () => {
  const inputs = new Map([["sample", ["hello"] as const]]);
  const late = Promise.withResolvers<string>();
  const calls: unknown[] = [];
  const probe: SandboxProgram = {
    inputs,
    grants: new Map([["mark", (x) => {
      calls.push(x);
      return late.promise;
    }]]),
    receiver:
      '(fn (x) (do (rbel/capability "mark" x) (rbel/capability "mark" "late")))',
  };
  const run = sandboxRunner(
    wasm,
    new Map([["probe", probe], ["echo", { inputs, receiver: "(fn (x) x)" }]]),
    { launches: 2, maxBytes: 32, timeoutMs: 1000 },
  );
  assert.deepEqual(await run(["probe", "sample", "32", "mark"]), [
    "limit",
    "time",
  ]);
  late.resolve("reply");
  assert.deepEqual(await run(["echo", "sample", "32"]), ["ok", "hello"]);
  assert.deepEqual(calls, ["hello"]);
});

test("a deadline interrupts synchronous evaluation after an async callback", async () => {
  const inputs = new Map([["sample", ["hello"] as const]]);
  const calls: unknown[] = [];
  const probe: SandboxProgram = {
    inputs,
    sources: new Map([[
      "count.rbel.md",
      '```rbel code\n(namespace nil) (define-function count-down (n) (if (= n 0) "done" (do (count-down (- n 1)) (count-down (- n 1)))))\n```\n',
    ]]),
    grants: new Map([["mark", async (x) => {
      calls.push(x);
      return x;
    }]]),
    receiver: '(fn (x) (do (rbel/capability "mark" x) (count-down 32)))',
  };
  const run = sandboxRunner(
    wasm,
    new Map([["probe", probe], ["echo", { inputs, receiver: "(fn (x) x)" }]]),
    { launches: 2, maxBytes: 32, timeoutMs: 1000 },
  );
  assert.deepEqual(await run(["probe", "sample", "32", "mark"]), [
    "limit",
    "time",
  ]);
  assert.deepEqual(calls, ["hello"]);
  assert.deepEqual(await run(["echo", "sample", "32"]), ["ok", "hello"]);
});

test("a deadline covers document loading before receiver evaluation", async () => {
  const calls: unknown[] = [];
  const probe: SandboxProgram = {
    inputs: new Map([["sample", ["hello"]]]),
    sources: new Map([[
      "wait.rbel.md",
      '```rbel code\n(namespace nil) (set ready (rbel/capability "wait" "load"))\n```\n',
    ]]),
    receiver: "(fn (x) x)",
    grants: new Map([["wait", (x) => {
      calls.push(x);
      return new Promise(() => {});
    }]]),
  };
  const run = sandboxRunner(wasm, new Map([["probe", probe]]), {
    launches: 1,
    maxBytes: 16,
    timeoutMs: 1000,
  });
  assert.deepEqual(await run(["probe", "sample", "16", "wait"]), [
    "limit",
    "time",
  ]);
  assert.deepEqual(calls, ["load"]);
});

test("the ordinary module cannot silently ignore a memory cap", () => {
  assert.throws(
    () =>
      sandboxRunner(wasm, new Map(), {
        launches: 1,
        maxBytes: 16,
        maxMemoryPages: 256,
      }),
    /sandbox Wasm/,
  );
  for (const timeoutMs of [-1, 0.1, NaN, 2147483648]) {
    assert.throws(() =>
      sandboxRunner(wasm, new Map(), { launches: 1, maxBytes: 16, timeoutMs })
    );
  }
});
