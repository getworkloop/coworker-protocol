import assert from "node:assert/strict";
import { RBel } from "./mod.ts";
import { denoSubprocessHost } from "./deno_subprocess.ts";

const wasm = await WebAssembly.compile(
  Deno.readFileSync(Deno.env.get("RBEL_WASM")!),
);
const start =
  '(do (set child (subprocess/start nil nil (quote inherit) "/bin/cat")) t)';
const read = "(subprocess/read-line (second child))";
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
      await vm.eval("(identical? 'running (subprocess/status (first child)))"),
      true,
    );
    const write =
      "(function (text) (do (rbel/write-text text (third child)) t))";
    await vm.evalText(write, "\uFEFFhé");
    let ticked = false;
    setTimeout(() => {
      ticked = true;
    }, 50);
    assert.equal(
      await vm.eval(
        "(identical? 'timeout (subprocess/read-line (second child) (rbel/deadline 1)))",
      ),
      true,
    );
    assert(ticked);
    await vm.evalText(write, "🚀\nsecond\n");
    assert.equal(await vm.eval(read), "\uFEFFhé🚀\n");
    assert.equal(await vm.eval(read), "second\n");
    await vm.eval("(do (bel/cls (third child)) t)");
    assert.equal(await vm.eval("(not " + read + ")"), true);
    assert.equal(
      await vm.eval(
        "(do (subprocess/wait (first child)) (bel/cls (second child)) (subprocess/status (first child)))",
      ),
      0,
    );
  } finally {
    await vm.close();
  }
});

Deno.test("a final line that names a pipe status is still text", async () => {
  const vm = await create();
  try {
    for (const line of ["pending", "timeout", "eof"]) {
      await vm.eval(start);
      await vm.evalText(
        "(function (text) (do (rbel/write-text text (third child)) (bel/cls (third child)) t))",
        line,
      );
      assert.equal(await vm.eval(read), line);
      assert.equal(await vm.eval("(not " + read + ")"), true);
      await vm.eval(
        "(do (bel/cls (second child)) (subprocess/wait (first child)) t)",
      );
    }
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
     (thread (let line (subprocess/read-line (second child) until) (set received line)))
     (while (not (rbel/capability "ready" t)) nil)
     (rbel/write-text "delivered" (third child))
     (rbel/write-text (list \lf) (third child)))`);
    assert(waiting);
    assert.equal(await vm.eval("received"), "delivered\n");
    assert.equal(
      await vm.eval(
        "(do (subprocess/kill (first child) t) (subprocess/wait (first child)) (subprocess/status (first child)))",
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
  const acknowledgements: boolean[] = [];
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
    const { method, id: requestId, params, result } = JSON.parse(payload);
    if (method === "initialized") return;
    const replies: unknown[] = [];
    const done = {
      method: "turn/completed",
      params: { threadId: "thread", turn: { id: "turn", status: "completed" } },
    };
    const tool = (rpc: number, name: string, args: unknown) => ({
      method: "item/tool/call",
      id: rpc,
      params: {
        threadId: "thread",
        turnId: "turn",
        callId: "call-" + rpc,
        tool: name,
        arguments: args,
      },
    });
    if (!method) {
      acknowledgements.push(result.success);
      const output = result.contentItems[0].text;
      if (requestId === 0) {
        assert.match(output, /complete nil/);
        replies.push(tool(1, "cwr_reply", { text: "recovered" }));
      } else if (requestId === 1) {
        assert.match(output, /complete t/);
        replies.push(tool(2, "cwr_reply", { text: "duplicate" }));
      } else replies.push(done);
    } else {
      if (method === "initialize") {
        assert.equal(params.capabilities.experimentalApi, true);
      }
      if (method === "thread/start") {
        assert.match(params.baseInstructions, /cwr_reply/);
        assert.deepEqual(
          params.dynamicTools.map((x: { name: string }) => x.name),
          [
            "cwr_reply",
            "cwr_list_actions",
            "cwr_invoke_action",
            "cwr_progress",
          ],
        );
      }
      if (method === "thread/inject_items") {
        assert.equal(params.items[0].call_id, params.items[1].call_id);
        assert.match(params.items[1].output, /author_ref you/);
      }
      replies.push({
        id: requestId,
        result: method === "thread/start"
          ? { thread: { id: "thread" } }
          : { turn: { id: "turn" } },
      });
      if (method === "turn/start") {
        assert.deepEqual(params.input, []);
        replies.push({
          method: "item/completed",
          params: {
            threadId: "thread",
            turnId: "turn",
            item: { type: "agentMessage", text: "never publish" },
          },
        });
        if (launches === 1) replies.push(done);
        else if (launches === 2) {
          const stray = tool(0, "cwr_reply", { text: "wrong turn" });
          stray.params.turnId = "stale";
          replies.push(stray);
        } else replies.push(tool(0, "cwr_progress", {}));
      }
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
    await assert.rejects(vm.evalText("hello/say", "two"), /response-failed/);
    assert.equal(await vm.evalText("hello/say", "three"), "recovered");
    assert.deepEqual(acknowledgements, [true, true, false]);
    assert.equal(
      await vm.eval(
        "(length (record/get (cwr/read--resource hello/session hello/conversation '(coworker-access)) 'message_refs))",
      ),
      4,
    );
    await vm.eval("(do (hello/stop) t)");
    assert.equal(launches, 3);
    assert.equal(stops, 3);
  } finally {
    await vm.close();
  }
});
