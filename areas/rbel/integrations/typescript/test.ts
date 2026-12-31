import { readFileSync } from "node:fs";
import assert from "node:assert/strict";
import { test } from "node:test";
import { now, RBel } from "./mod.ts";
import { entry, files, nested, wasm } from "./fixture.ts";
test("load reads UTF-8 sources once without JSON, including empty and large files", async () => {
  const sources = new Map([
    ["empty.bel", ""],
    ["pkg", null],
    [
      "café.rbel.md",
      "# " + "x".repeat(1024 * 1024) +
      '\n```rbel code\n(namespace nil) (set greeting "café")\n```\n',
    ],
  ]);
  const reads: string[] = [];
  const get = sources.get.bind(sources);
  sources.get = (key) => {
    reads.push(key);
    return get(key);
  };
  const vm = await RBel.create(wasm, sources);
  try {
    const { parse, stringify } = JSON;
    const unexpected = () => {
      throw Error("JSON during source load");
    };
    try {
      JSON.parse = JSON.stringify = unexpected;
      assert.throws(() => vm.load("pkg"), /got a directory/);
      vm.load("empty.bel");
      vm.load("café.rbel.md");
    } finally {
      JSON.parse = parse;
      JSON.stringify = stringify;
    }
    assert.deepEqual(reads, ["pkg", "empty.bel", "café.rbel.md"]);
    assert.equal(vm.eval("greeting"), "café");
    assert.equal(vm.eval('(rbel/capability "read-source" "pkg")'), null);
    assert.equal(vm.eval('(rbel/capability "read-source" "empty.bel")'), "");
  } finally {
    vm.close();
  }
});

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
  const first = vm.evalList("hello/conversation");
  assert.deepEqual(first, ["hello-graph", "conversation", 1]);
  assert.equal(
    vm.eval(
      "(not (record/get (cwr/read--resource hello/session hello/conversation (cwr/get--session-grants hello/session)) 'message_refs))",
    ),
    true,
  );
  assert.deepEqual(vm.evalList("hello/conversation"), first);
  vm.close();
});

test("list results preserve nested data and transfer a large result once", async () => {
  const vm = await RBel.create(wasm);
  try {
    assert.deepEqual(vm.evalList("nil"), []);
    assert.throws(() => vm.evalList("1"), /expected a list result/);
    assert.throws(() => vm.evalList("(list 1/2)"), /safe integer/);
    assert.throws(
      () => vm.evalList("(let x (list 1) (bel/xdr x x) x)"),
      /cyclic list/,
    );
    const text = '\uFEFF"()\n\0🚀';
    assert.deepEqual(
      vm.evalList("(function (a b) (list 'key (list a b -7) nil))", text, ""),
      ["key", [text, null, -7], null],
    );
    const payload = "🚀".repeat(45000);
    vm.eval("(do (set calls 0) t)");
    const result = vm.evalList(
      "(function (x) (do (set calls (+ calls 1)) (list x x x x x x)))",
      payload,
    );
    assert.deepEqual(result, Array(6).fill(payload));
    assert.equal(vm.eval("calls"), 1);
  } finally {
    vm.close();
  }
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
  assert.equal(
    vm.evalText("(function (a b c) (append a b c))", data, "", "終"),
    data + "終",
  );
  const other = await RBel.create(wasm);
  assert.throws(() => other.evalText("test/echo", data), /test\/echo/);
  other.close();
  vm.close();
  assert.throws(() => vm.eval("1"), /closed/);
});

test("the host grants wall time explicitly in Unix milliseconds", async () => {
  const denied = await RBel.create(wasm, { capabilities: {} });
  try {
    await assert.rejects(
      denied.eval("(rbel/now)"),
      /Unsupported capability: now/,
    );
  } finally {
    await denied.close();
  }
  const vm = await RBel.create(wasm, { capabilities: { now } });
  try {
    const before = Date.now();
    const [instant] = await vm.evalList("(list (rbel/now))");
    assert.ok(
      typeof instant === "number" && instant >= before && instant <= Date.now(),
    );
    await assert.rejects(
      vm.eval('(rbel/capability "now" "seconds")'),
      /Expected milliseconds/,
    );
  } finally {
    await vm.close();
  }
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

test("eval and evalText return raw text without JSON", async () => {
  const vm = await RBel.create(wasm);
  try {
    const data = '\uFEFF"🚀\n\0';
    const { parse } = JSON;
    try {
      JSON.parse = () => {
        throw Error("JSON during text evaluation");
      };
      assert.equal(vm.eval("nil"), "");
      assert.equal(vm.eval('"null"'), "null");
      assert.equal(vm.evalText("(fn (x) x)", data), data);
      assert.equal(
        vm.evalText("(fn (x y) (append x y))", data, "s"),
        data + "s",
      );
    } finally {
      JSON.parse = parse;
    }
    assert.equal(vm.eval("'null"), null);
    assert.equal(vm.evalText("(fn (x) t)", data), true);
    assert.equal(vm.evalText("(fn (x y) 42)", data, ""), 42);
  } finally {
    vm.close();
  }
});

test("large text results are transferred without repeating either operation", async () => {
  const vm = await RBel.create(wasm);
  try {
    const text = "🚀".repeat(262144);
    const echo = "(fn (x) (do (set payload x) (set calls (+ calls 1)) x))";
    vm.eval("(do (set calls 0) t)");
    assert.equal(vm.evalText(echo, text), text);
    assert.equal(vm.eval("(do (set calls (+ calls 1)) payload)"), text);
    assert.equal(vm.eval("calls"), 2);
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

test("clock discovery and text calls work without JSON", async () => {
  const calls: unknown[] = [];
  const vm = await RBel.create(wasm, {
    capabilities: {
      clock: (zone) => {
        calls.push(zone);
        return zone;
      },
      count: () => 42,
    },
  });
  const zone = "\uFEFF東京\n🕘";
  try {
    const { parse, stringify } = JSON;
    const unexpected = () => {
      throw Error("JSON during a text call");
    };
    let result;
    try {
      JSON.parse = JSON.stringify = unexpected;
      result = await vm.evalList(
        `(fn (zone) (list (rbel/capability "has-capability" "clock")
                          (rbel/capability "has-capability" "absent")
                          (rbel/capability "clock" zone)
                          (rbel/capability "clock" "")))`,
        zone,
      );
    } finally {
      JSON.parse = parse;
      JSON.stringify = stringify;
    }
    assert.deepEqual(result, ["available", "missing", zone, null]);
    assert.deepEqual(calls, [zone, ""]);
    assert.equal(await vm.eval('(rbel/capability "count" "items")'), 42);
  } finally {
    await vm.close();
  }
});

test("a suspended evaluator rejects overlap and resumes each callback once", async () => {
  const entered = Promise.withResolvers<void>();
  const release = Promise.withResolvers<void>();
  const seen: unknown[] = [];
  const vm = await RBel.create(wasm, {
    capabilities: {
      echo: async (value) => {
        seen.push(value);
        entered.resolve();
        await release.promise;
        return value;
      },
    },
  });
  try {
    const pending = vm.evalList(
      `(let call rbel/capability
         (map '(1 2) (fn (x) (apply call (list "echo" x)))))`,
    );
    await Promise.race([entered.promise, pending]);
    await assert.rejects(vm.eval("42"), /busy/);
    release.resolve();
    assert.deepEqual(await pending, [1, 2]);
    assert.deepEqual(seen, [1, 2]);
    assert.equal(
      await vm.eval('(ccc (fn (k) (+ 1 (rbel/capability "echo" 41))))'),
      42,
    );
    assert.equal(
      await vm.eval(
        '(do (set cleaned 0) (after (rbel/capability "echo" 41) (set cleaned 1)) cleaned)',
      ),
      1,
    );
    assert.equal(
      await vm.eval(
        '(do (set answer 0) (thread (set answer (rbel/capability "echo" 41))) answer)',
      ),
      41,
    );
    assert.equal(await vm.eval("(rbel/capability 'echo)"), "");
    assert.deepEqual(seen, [1, 2, 41, 41, 41, ""]);
  } finally {
    release.resolve();
    await vm.close();
  }
});

test("OpenResponses resumes with the host reply after an async POST", async () => {
  const paths = [
    "areas/cwr/python/http.rbel.md",
    "areas/cwr/adapters/openresponses.rbel.md",
  ];
  const sources = new Map<string, string>();
  for (const path of paths) {
    const file = new URL("../../../../" + path, import.meta.url);
    sources.set(path, readFileSync(file, "utf8"));
  }
  const endpoint = "https://example.test/responses";
  const calls: unknown[] = [];
  const vm = await RBel.create(wasm, {
    sources,
    capabilities: {
      http: async (args) => {
        calls.push(args);
        await Promise.resolve();
        return '{"ok":true,"output":"hello back"}';
      },
    },
  });
  try {
    for (const path of paths) await vm.load(path);
    const reply = await vm.evalText(
      "cwr/adapters/openresponses/create",
      endpoint,
      "model",
      "hello",
    );
    assert.equal(reply, '{"ok":true,"output":"hello back"}');
    assert.equal(calls.length, 1);
    const [url, body] = calls[0] as string[];
    assert.equal(url, endpoint);
    assert.deepEqual(JSON.parse(body), { model: "model", input: "hello" });
  } finally {
    await vm.close();
  }
});

test("read-text resolves the active document's asset without evaluating it", async () => {
  const pack = readFileSync(
    new URL("./fixtures/read-text.rbel.md", import.meta.url),
    "utf8",
  );
  const markup = "\uFEFF<html>雪😀\r\n```rbel code\n(error 'oops)\n```\n" +
    "<p>prototype</p>".repeat(27_700) + "</html>";
  const sources = new Map([
    [
      "main.rbel.md",
      "```rbel code\n(namespace nil)\n" +
      "(bind-resources '((~prototype html) (~missing absent)))\n" +
      '(require "nested/pack.rbel.md")\n' +
      '(require "sibling.rbel.md")\n' +
      '(set outer-html (std/io/read-text "~prototype"))\n```\n',
    ],
    ["nested/pack.rbel.md", pack],
    [
      "sibling.rbel.md",
      "```rbel code\n(namespace nil)\n" +
      "(def sibling-read (alias) (std/io/read-text alias))\n```\n",
    ],
    ["prototype.html", markup],
    ["empty.html", ""],
    ["absent", "must not use the ID as a source path"],
    ["~unknown", "must not use the alias as a source path"],
  ]);
  const reads: string[] = [];
  const get = sources.get.bind(sources);
  sources.get = (key) => {
    reads.push(key);
    return get(key);
  };
  const vm = await RBel.create(wasm, sources, {
    resources: new Map([["html", "empty.html"]]),
    overrides: new Map([
      ["nested/pack.rbel.md", new Map([["~prototype", "prototype.html"]])],
    ]),
  });
  try {
    vm.load("main.rbel.md");
    assert.equal(vm.eval("prototype-html"), markup);
    assert.throws(
      () => vm.eval('(sibling-read "~prototype")'),
      /unknown binding/,
    );
    assert.equal(vm.eval('(read-prototype-later "~prototype")'), markup);
    assert.equal(vm.eval("outer-html"), "");
    assert.throws(
      () => vm.eval('(std/io/read-text "~missing")'),
      /unresolved binding/,
    );
    assert.throws(
      () => vm.eval('(std/io/read-text "~unknown")'),
      /unknown binding/,
    );
    assert.deepEqual(reads, [
      "main.rbel.md",
      "nested/pack.rbel.md",
      "prototype.html",
      "sibling.rbel.md",
      "empty.html",
      "prototype.html",
    ]);
  } finally {
    vm.close();
  }
});
