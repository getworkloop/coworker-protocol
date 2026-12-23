import assert from "node:assert/strict";
import { test } from "node:test";
import { RBel } from "./mod.ts";
import { entry, files, nested, wasm } from "./fixture.ts";
test("a missing nested document identifies the resolved path", async () => {
  const missing = new Map(files);
  missing.delete(nested);
  const vm = await RBel.create(wasm, missing);
  assert.throws(() => vm.load(entry), (e: Error) => e.message.includes(nested));
  vm.close();
});

test("a throwing source provider releases the evaluator", async () => {
  const sources = new Map<string, string>();
  sources.get = () => {
    throw new Error("read failed");
  };
  const vm = await RBel.create(wasm, sources);
  try {
    assert.throws(() => vm.load(entry), /Source lookup failed/);
    assert.equal(vm.eval("1"), 1);
  } finally {
    vm.close();
  }
});

test("Hello Assistant keeps the same readable conversation across calls", async () => {
  const vm = await RBel.create(wasm, files);
  vm.load(entry);
  assert.equal(
    vm.eval(
      "(and hello/graph hello/session hello/conversation (not codex-app-server/server))",
    ),
    true,
  );
  const ref =
    "(list 'array (symbol-to-text (first hello/conversation)) (symbol-to-text (second hello/conversation)) (third hello/conversation))";
  const first = vm.eval(ref);
  assert.deepEqual(first, ["hello-graph", "conversation", 1]);
  assert.equal(
    vm.eval(
      "(not (record/get (cwr/read--resource hello/session hello/conversation (cwr/get--session-grants hello/session)) 'message_refs))",
    ),
    true,
  );
  assert.deepEqual(vm.eval(ref), first);
  vm.close();
});

test("text stays data, examples stay inert, and state is private", async () => {
  const source = [
    "```rbel code",
    "(namespace test)",
    "(def echo (text) text)",
    "(export echo)",
    "```",
    "```rbel example",
    '(err "example ran")',
    "```",
  ].join("\n");
  const vm = await RBel.create(wasm, new Map([["echo.rbel.md", source]]));
  vm.load("echo.rbel.md");
  const data = '"); (err "oops")\n café 🚀\0';
  assert.equal(vm.evalText("test/echo", data), data);
  assert.deepEqual(
    vm.evalText("(function (a b c) (list 'array a b c))", data, "", "終"),
    [data, "", "終"],
  );
  const other = await RBel.create(wasm);
  assert.throws(() => other.evalText("test/echo", data), /test\/echo/);
  other.close();
  vm.close();
  assert.throws(() => vm.eval("1"), /closed/);
});

test("async host resumes a persistent call once and reports capability errors", async () => {
  let calls = 0;
  const vm = await RBel.create(wasm, {
    capabilities: {
      echo: async (x) => {
        calls++;
        await new Promise((r) => setTimeout(r, 5));
        return x;
      },
      fail: () => Promise.reject(new Error("offline")),
    },
  });
  try {
    assert.equal(
      await vm.evalText('(fn (x) (rbel/capability "echo" x))', "hi"),
      "hi",
    );
    assert.equal(calls, 1);
    await assert.rejects(vm.eval('(rbel/capability "fail" t)'), /offline/);
    assert.equal(await vm.eval("(+ 20 22)"), 42);
  } finally {
    await vm.close();
  }
});

test("a large eval result is transferred without repeating the operation", async () => {
  const vm = await RBel.create(wasm);
  try {
    const text = "\u0001".repeat(175000) + "🚀";
    vm.evalText("(fn (x) (do (set payload x) (set calls 0) t))", text);
    assert.equal(vm.eval("(do (set calls (+ calls 1)) payload)"), text);
    assert.equal(vm.eval("calls"), 1);
  } finally {
    vm.close();
  }
});

test("require shares resolved host paths and bel/load refreshes them", async () => {
  const sources = new Map([[
    "pkg/value.bel",
    "(namespace nil) (set answer 1)",
  ]]);
  const vm = await RBel.create(wasm, sources);
  try {
    vm.eval('(require "pkg/value.bel")');
    sources.set("pkg/value.bel", "(namespace nil) (set answer 2)");
    assert.equal(vm.eval('(rbel/loader/loaded? "~@/pkg/value.bel")'), true);
    vm.eval('(require "pkg/./value.bel")');
    assert.equal(vm.eval("answer"), 1);
    vm.eval('(bel/load "pkg/value.bel")');
    assert.equal(vm.eval("answer"), 2);
  } finally {
    vm.close();
  }
});

test("vm.load leaves a relative origin without keeping the entry active", async () => {
  const sources = new Map([[
    "pkg/value.bel",
    "(namespace nil) (set answer 1)",
  ]]);
  const vm = await RBel.create(wasm, sources);
  try {
    vm.load("pkg/value.bel");
    sources.set("pkg/value.bel", "(namespace nil) (set answer 2)");
    assert.equal(vm.eval('(rbel/loader/loaded? "~@/pkg/value.bel")'), true);
    vm.eval('(require "./value.bel")');
    assert.equal(vm.eval("answer"), 1);
    vm.eval('(bel/load "./value.bel")');
    assert.equal(vm.eval("answer"), 2);
    sources.set("pkg/value.bel", '(require "./value.bel")');
    assert.throws(() => vm.load("pkg/value.bel"), /cyclic load/);
  } finally {
    vm.close();
  }
});
