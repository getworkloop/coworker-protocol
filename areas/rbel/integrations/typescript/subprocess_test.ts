import assert from "node:assert/strict";
import { RBel } from "./mod.ts";
import { denoSubprocessHost } from "./deno_subprocess.ts";

const wasm = await WebAssembly.compile(
  Deno.readFileSync(Deno.env.get("RBEL_WASM")!),
);
const start =
  '(do (set child (subprocess/start nil nil (quote inherit) "/bin/cat")) t)';
const read = "(subprocess/read-line (cadr child))";
const create = () =>
  RBel.create(wasm, {
    capabilities: {
      subprocess: denoSubprocessHost((exe, args) =>
        exe === "/bin/cat" && !args.length
      ),
    },
  });

Deno.test("hosted pipes preserve partial lines, Unicode, deadlines, EOF and exit status", async () => {
  const vm = await create();
  try {
    await assert.rejects(
      vm.eval('(subprocess/start nil nil nil "/bin/false")'),
      /denied/,
    );
    await vm.eval(start);
    assert.equal(
      await vm.eval("(id 'running (subprocess/status (car child)))"),
      true,
    );
    const write = "(fn (text) (do (rbel/write-text text (caddr child)) t))";
    await vm.evalText(write, "\uFEFFhé");
    let ticked = false;
    setTimeout(() => {
      ticked = true;
    }, 50);
    assert.equal(
      await vm.eval(
        "(id 'timeout (subprocess/read-line (cadr child) (rbel/deadline 1)))",
      ),
      true,
    );
    assert(ticked);
    await vm.evalText(write, "🚀\nsecond\n");
    assert.equal(await vm.eval(read), "\uFEFFhé🚀\n");
    assert.equal(await vm.eval(read), "second\n");
    await vm.eval("(do (cls (caddr child)) t)");
    assert.equal(await vm.eval("(no " + read + ")"), true);
    assert.equal(
      await vm.eval(
        "(do (subprocess/wait (car child)) (cls (cadr child)) (subprocess/status (car child)))",
      ),
      0,
    );
  } finally {
    await vm.close();
  }
});

Deno.test("a timed-out reader rejects oversized unterminated lines", async () => {
  const host = denoSubprocessHost((exe) => exe === "/bin/cat");
  try {
    const [, out, input] = await host([
      "start",
      "pipe",
      "pipe",
      "inherit",
      "/bin/cat",
    ]) as string[];
    assert.equal(await host(["read-line", out, "5"]), "timeout");
    await host(["write", input, "é".repeat(524289)]);
    await assert.rejects(async () => {
      while (await host(["read-line", out, "1000"]) === "pending") {
        /* poll */
      }
    }, /line exceeds 1 MiB/);
  } finally {
    await host.close!();
  }
});

Deno.test("close interrupts a pending read and reaps the child", async () => {
  const vm = await create();
  try {
    await vm.eval(start);
    const done = vm.eval(read).then(
      (value) => assert.equal(value, ""),
      (error) => assert.match(String(error), /closed|cancel|abort/i),
    );
    await assert.rejects(vm.eval("1"), /busy/);
    await new Promise((r) => setTimeout(r, 60));
    await vm.close();
    await done;
    await assert.rejects(vm.eval("1"), /closed/);
  } finally {
    await vm.close();
  }
});

Deno.test("an RBel writer runs after its sibling's read is pending", async () => {
  const host = denoSubprocessHost((exe, args) =>
    exe === "/bin/cat" && !args.length
  );
  let waiting = false;
  let checks = 0;
  const subprocess = Object.assign(async (request: unknown) => {
    const response = await host(request);
    if (response === "pending") waiting = true;
    return response;
  }, { close: host.close });
  const vm = await RBel.create(wasm, {
    capabilities: {
      subprocess,
      ready: () => waiting || ++checks > 50 ? "yes" : "",
    },
  });
  try {
    await vm.eval(start);
    await vm.eval("(do (set until (rbel/deadline 20)) t)");
    // set is atomic in Bel. Finish the read before assigning its result.
    await vm.eval(String.raw`(do
     (thread (let line (subprocess/read-line (cadr child) until) (set received line)))
     (while (no (rbel/capability "ready" t)) nil)
     (rbel/write-text "delivered" (caddr child))
     (rbel/write-text (list \lf) (caddr child)))`);
    assert(waiting);
    assert.equal(await vm.eval("received"), "delivered\n");
    assert.equal(
      await vm.eval(
        "(do (subprocess/kill (car child) t) (subprocess/wait (car child)) (subprocess/status (car child)))",
      ),
      137,
    );
  } finally {
    await vm.close();
  }
});

Deno.test("Hello Assistant discards a failed server and starts a fresh one", async () => {
  const { entry, files } = await import("./fixture.ts");
  const host = denoSubprocessHost((program, args) =>
    program === "/bin/cat" && !args.length
  );
  let launches = 0, stops = 0;
  // Use cat as the server. Feed it scripted replies through the real stdin pipe.
  const subprocess = Object.assign(async (request: unknown) => {
    assert(Array.isArray(request));
    const [op, id, payload] = request;
    if (op === "start") {
      assert.deepEqual(request.slice(4), ["codex", "app-server"]);
      launches++;
      return await host([...request.slice(0, 4), "/bin/cat"]);
    }
    if (op === "wait") {
      const status = await host(request);
      if (status === "done") stops++;
      return status;
    }
    if (op !== "write") return await host(request);
    if (payload === "\n") return;
    const { method, id: requestId } = JSON.parse(payload);
    if (method === "initialized") return;
    const result = method === "initialize"
      ? { ready: true }
      : method === "thread/start"
      ? { thread: { id: "thread" } }
      : { turn: { id: "turn" } };
    const replies: unknown[] = [{ id: requestId, result }];
    if (method === "turn/start") {
      replies.push({
        method: "item/completed",
        params: {
          threadId: "thread",
          turnId: "turn",
          item: { type: "agentMessage", text: "recovered" },
        },
      }, {
        method: "turn/completed",
        params: {
          threadId: "thread",
          turn: { id: "turn", status: launches === 1 ? "failed" : "completed" },
        },
      });
    }
    return await host([
      "write",
      id,
      replies.map((r) => JSON.stringify(r) + "\n").join(""),
    ]);
  }, { close: host.close });
  const vm = await RBel.create(wasm, {
    sources: files,
    capabilities: { subprocess },
  });
  try {
    await vm.load(entry);
    await assert.rejects(vm.evalText("hello/say", "one"), /response-failed/);
    assert.equal(stops, 1);
    assert.equal(await vm.evalText("hello/say", "two"), "recovered");
    await vm.eval("(do (hello/stop) t)");
    assert.equal(launches, 2);
    assert.equal(stops, 2);
  } finally {
    await vm.close();
  }
});
