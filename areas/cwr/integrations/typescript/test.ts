import { formatTime } from "./clock.ts";
import { test } from "node:test";
import assert from "node:assert/strict";
import {
  entry,
  files,
  wasm,
} from "../../../rbel/integrations/typescript/fixture.ts";
import { CWR, type Options } from "./mod.ts";

async function fixture(
  setup = "",
  capabilities?: Options["capabilities"],
  pack = files,
) {
  const sources = new Map(pack);
  sources.set(
    "fixture.rbel.md",
    [
      "```rbel code",
      "(namespace nil)",
      `(require "~@/${entry}")`,
      '(set hello/model-turn (fn (k p i perform) (perform "test" "cwr_reply" (list (list "text" "pong")))))',
      setup,
      "```",
    ].join("\n"),
  );
  const runtime = await CWR.create(wasm, { sources, capabilities });
  try {
    const conversation = await runtime.loadPack("fixture.rbel.md", "hello");
    return { runtime, conversation };
  } catch (error) {
    await runtime.close();
    throw error;
  }
}

test("events match two CWR turns and distinct conversations stay separate", async () => {
  const { runtime, conversation: c } = await fixture();
  try {
    assert.equal(runtime.openConversation(), c);
    assert.deepEqual(c.ref, ["hello-graph", "conversation", 1]);
    assert.deepEqual(await c.readMessages(), []);
    const stream = c.events().getReader();
    const other = await runtime.createConversation();
    assert.notDeepEqual(other.ref, c.ref);
    assert.equal(runtime.openConversation([...other.ref]), other);
    assert.throws(
      () =>
        runtime.openConversation([
          "another-graph",
          "conversation",
          other.ref[2],
        ]),
      /not open/,
    );
    const text = ' ")(err "never")\n🐦';
    const [first, second] = await Promise.all([
      c.sendMessage(text),
      c.sendMessage("again"),
    ]);
    const replies = await Promise.all([first.completion, second.completion]);
    const history = await c.readMessages();
    assert.deepEqual(history, [
      first.message,
      replies[0],
      second.message,
      replies[1],
    ]);
    assert.deepEqual(history.map((m) => m.text), [
      text,
      "pong",
      "again",
      "pong",
    ]);
    assert.deepEqual(history.map((m) => m.authorRef), [
      "you",
      "assistant",
      "you",
      "assistant",
    ]);
    assert.equal(new Set(history.map((m) => JSON.stringify(m.ref))).size, 4);
    for (const [i, m] of history.entries()) {
      assert.deepEqual(m.conversationRef, c.ref);
      assert.deepEqual(m.replyToMessageRef, i % 2 ? history[i - 1].ref : null);
    }
    assert.deepEqual(await other.readMessages(), []);
    const later = c.events().getReader();
    await (await other.sendMessage("other")).completion;
    await later.cancel();
    assert.equal((await later.read()).done, true);
    await runtime.close();
    for (const m of history) assert.deepEqual((await stream.read()).value, m);
    assert.equal((await stream.read()).done, true);
    await assert.rejects(c.readMessages(), /closed/);
  } finally {
    await runtime.close();
  }
});

test("history and individual messages can exceed the Wasm result limit", async () => {
  const { runtime, conversation } = await fixture();
  try {
    const text = "\u0001".repeat(175000) + "🚀";
    for (const post of [text, "still here"]) {
      const receipt = await conversation.sendMessage(post);
      assert.equal(receipt.message.text, post);
      await receipt.completion;
    }
    const history = await conversation.readMessages();
    assert.deepEqual(history.map((m) => m.text), [
      text,
      "pong",
      "still here",
      "pong",
    ]);
  } finally {
    await runtime.close();
  }
});

test("history spans pages in commit order", async () => {
  const { runtime, conversation } = await fixture();
  try {
    const expected = [];
    for (let i = 0; i < 17; i++) {
      const receipt = await conversation.sendMessage(String(i));
      expected.push(receipt.message, await receipt.completion);
    }
    assert.deepEqual(await conversation.readMessages(), expected);
  } finally {
    await runtime.close();
  }
});

test("CWR denies conversation creation and sending for the assistant session", async () => {
  const { runtime, conversation: c } = await fixture(
    "(set hello/session (cwr/open--session hello/graph 'assistant 'assistant/codex))",
  );
  try {
    await assert.rejects(runtime.createConversation(), /permission-denied/);
    await assert.rejects(c.sendMessage("no"), /permission-denied/);
    assert.deepEqual(await c.readMessages(), []);
  } finally {
    await runtime.close();
  }
});

test("failed dispatch reports the error and publishes the committed post", async () => {
  const { runtime, conversation: c } = await fixture(
    "(set hello/model-turn (fn (k p i perform) (err 'failed)))",
  );
  try {
    const stream = c.events().getReader();
    const receipt = await c.sendMessage("test");
    await assert.rejects(receipt.completion, /response-failed/);
    const history = await c.readMessages();
    assert.equal(history.length, 1);
    await runtime.close();
    assert.deepEqual((await stream.read()).value, history[0]);
    assert.equal((await stream.read()).done, true);
  } finally {
    await runtime.close();
  }
});

test("close ends subscriptions and releases an in-flight host call once", async () => {
  const started = Promise.withResolvers<void>();
  const pending = Promise.withResolvers<string>();
  let closes = 0;
  const wait = Object.assign(() => {
    started.resolve();
    return pending.promise;
  }, {
    close: () => {
      closes++;
      pending.reject(new Error("closed"));
      return Promise.resolve();
    },
  });
  const { runtime, conversation } = await fixture(
    '(set hello/model-turn (fn (k p i perform) (rbel/capability "wait" (to-text p))))',
    { wait },
  );
  try {
    const reader = conversation.events().getReader();
    const receipt = await conversation.sendMessage("hold");
    await started.promise;
    assert.deepEqual((await reader.read()).value, receipt.message);
    assert.deepEqual(await conversation.readMessages(), [receipt.message]);
    const stopped = assert.rejects(
      receipt.completion,
      /closed|response-failed/,
    );
    const queued = assert.rejects(conversation.sendMessage("next"), /closed/);
    await Promise.all([runtime.close(), runtime.close(), stopped, queued]);
    assert.equal((await reader.read()).done, true);
    assert.equal(closes, 1);
  } finally {
    await runtime.close();
  }
});

test("losing the acknowledgement after a committed reply preserves one reply", async () => {
  const { runtime, conversation: c } = await fixture(
    `(set hello/model-turn (fn (k p i perform)
       (do (perform "test" "cwr_reply" (list (list "text" "committed")))
           (err 'lost-ack))))`,
  );
  try {
    const receipt = await c.sendMessage("hello");
    const reply = await receipt.completion;
    assert.equal(reply.text, "committed");
    assert.deepEqual(reply.replyToMessageRef, receipt.message.ref);
    assert.deepEqual(await c.readMessages(), [receipt.message, reply]);
  } finally {
    await runtime.close();
  }
});

test("discover, run and replay a clock call under a pending response", async () => {
  let calls = 0;
  let reads = 0;
  const { runtime, conversation } = await fixture(
    `
    (set hello/model-turn (fn (k p i perform)
      (with (catalog (perform "list" "cwr_list_actions" nil)
              address (record/get (first (record/get catalog 'result)) 'address)
              args (list (list "address" address) '("input" (("timezone" "Asia/Tokyo"))))
              first-call (perform "clock" "cwr_invoke_action" args)
              replay (perform "clock" "cwr_invoke_action" args))
        (if (not (= first-call replay)) (err 'replay-mismatch))
        (perform "reply" "cwr_reply"
          (list (list "text" (record/get (record/get replay 'result) "time")))))))`,
    {
      now: (unit) => {
        assert.equal(unit, "milliseconds");
        reads++;
        return String(Date.parse("2026-12-16T00:15:00Z"));
      },
      "format-time": (request) => {
        calls++;
        assert.deepEqual(request, [
          String(Date.parse("2026-12-16T00:15:00Z")),
          "Asia/Tokyo",
        ]);
        return "09:15 JST";
      },
    },
  );
  try {
    const receipt = await conversation.sendMessage("Tokyo?");
    const reply = await receipt.completion;
    assert.equal(reply.text, "09:15 JST");
    assert.deepEqual(reply.replyToMessageRef, receipt.messageRef);
    assert.equal(calls, 1);
    assert.equal(reads, 1);
    assert.equal((await conversation.readMessages()).length, 2);
  } finally {
    await runtime.close();
  }
});

test("direct calls validate address and input before reaching the clock", async () => {
  let calls = 0;
  let reads = 0;
  const { runtime, conversation } = await fixture(
    `
    (set hello/model-turn (fn (k p i perform)
      (with (invoke (fn (call address zone)
                       (perform call "cwr_invoke_action"
                         (list (list "address" address)
                               (list "input" (list (list "timezone" zone))))))
              unknown (safe (invoke "unknown" "@other--get--time" "Asia/Tokyo"))
              invalid (invoke "bad" "@clock--get--time" 42)
              extra (perform "extra" "cwr_invoke_action"
                      '(("address" "@clock--get--time")
                        ("input" (("timezone" "Asia/Tokyo") ("extra" 1)))))
              valid (invoke "ok" "@clock--get--time" "Asia/Tokyo"))
        (if (or unknown (not (= 400 (record/get invalid 'status_code)))
                        (not (= 400 (record/get extra 'status_code))))
            (err 'invalid-call-accepted))
        (perform "reply" "cwr_reply"
          (list (list "text" (record/get (record/get valid 'result) "time")))))))`,
    {
      now: (unit) => {
        assert.equal(unit, "milliseconds");
        reads++;
        return String(Date.parse("2026-12-16T00:15:00Z"));
      },
      "format-time": (request) => {
        calls++;
        return formatTime(request);
      },
    },
  );
  try {
    const receipt = await conversation.sendMessage("Tokyo?");
    assert.match((await receipt.completion).text, /09:15:00/);
    assert.equal(calls, 1);
    assert.equal(reads, 1);
    assert.equal(formatTime(["0", "not/a/zone"]), "");
    assert.equal(formatTime(["", "UTC"]), "");
  } finally {
    await runtime.close();
  }
});

for (const missing of ["time grant", "clock host", "formatter"]) {
  test(`without the ${missing} the clock is hidden and cannot be called`, async () => {
    let calls = 0;
    function unexpected() {
      calls++;
      return "unexpected";
    }
    const sources = new Map(files);
    if (missing === "time grant") {
      sources.set(
        entry,
        sources.get(entry)!.replace(
          "(assistant-time assistant (get--time))",
          "",
        ),
      );
    }
    const { runtime, conversation } = await fixture(
      `
    (set hello/model-turn (fn (k p i perform)
      (if (or (record/get (perform "list" "cwr_list_actions" nil) 'result)
              (safe (perform "direct" "cwr_invoke_action"
                '(("address" "@clock--get--time") ("input" (("timezone" "Asia/Tokyo")))))))
          (err 'unexpected-access))
      (perform "reply" "cwr_reply" '(("text" "unavailable")))))`,
      {
        ...missing === "clock host" ? {} : { now: unexpected },
        ...missing === "formatter" ? {} : { "format-time": unexpected },
      },
      sources,
    );
    try {
      const receipt = await conversation.sendMessage("Tokyo?");
      assert.equal((await receipt.completion).text, "unavailable");
      assert.equal(calls, 0);
    } finally {
      await runtime.close();
    }
  });
}
