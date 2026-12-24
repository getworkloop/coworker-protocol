import { test } from "node:test";
import assert from "node:assert/strict";
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import {
  entry,
  files,
  wasm,
} from "../../../rbel/integrations/typescript/fixture.ts";
import { sqliteLog } from "../../../rbel/integrations/typescript/log.ts";
import { CWR } from "./mod.ts";
test("restart between admission and execution preserves exactly one reply", async () => {
  const sources = new Map(files);
  for (
    const path of [
      "projects/rbel-log/log.rbel.md",
      "areas/cwr/adapters/graph-log.rbel.md",
      "areas/cwr/adapters/local-prompts.rbel.md",
    ]
  ) {
    sources.set(
      path,
      readFileSync(new URL("../../../../" + path, import.meta.url), "utf8"),
    );
  }
  sources.set(
    "fixture.rbel.md",
    [
      "```rbel code",
      "(namespace nil)",
      `(require "~@/${entry}")`,
      '(set hello/model-turn (fn (k p i perform) (rbel/capability "count" "call") (perform "test" "cwr_reply" (list (list "text" "pong")))))',
      "```",
    ].join("\n"),
  );
  const dir = mkdtempSync(join(tmpdir(), "cwr-"));
  const started = Promise.withResolvers<void>();
  const release = Promise.withResolvers<string>();
  let calls = 0;
  let instant = 1700000000123;
  let runtime: CWR | undefined;
  async function open() {
    runtime = await CWR.create(wasm, {
      sources,
      logRevision: "test-v1",
      paused: true,
      capabilities: {
        now: () => String(instant),
        log: sqliteLog(join(dir, "test.db")),
        count: () => {
          calls++;
          started.resolve();
          return release.promise;
        },
      },
    });
    await runtime.loadPack("fixture.rbel.md", "hello");
    return runtime;
  }
  try {
    const first = await open();
    const chat = await first.createConversation();
    const text = 'hello "world"\n🚀';
    const key = 'one\n"key"';
    const metadata = 'source "β"\nline two';
    await assert.rejects(
      chat.sendMessage(text, "\ud800", metadata),
      /well-formed Unicode/,
    );
    const receipt = await chat.sendMessage(text, key, metadata);
    assert.equal(receipt.message.text, text);
    await first.close();
    await assert.rejects(receipt.completion, /closed/);
    assert.equal(receipt.message.occurredAt, instant);
    instant += 60000;
    assert.equal(calls, 0);
    const second = await open();
    const other = second.openConversation(chat.ref);
    assert.deepEqual(await other.readMessages(), [receipt.message]);
    assert.equal(second.admissions.length, 1);
    assert.equal(second.admissions[0].state, "pending");
    const retry = await other.sendMessage(text, key, metadata);
    assert.deepEqual(retry.messageRef, receipt.messageRef);
    await assert.rejects(
      other.sendMessage("changed", key, metadata),
      /Conflicting/,
    );
    await assert.rejects(
      other.sendMessage(text, key, "changed"),
      /Conflicting/,
    );
    second.resume();
    await started.promise;
    const timer = setTimeout(
      () => release.reject(Error("Retry blocked behind provider")),
      3000,
    );
    try {
      assert.equal(await other.sendMessage(text, key, metadata), retry);
      assert.equal(second.admissions[0].state, "running");
    } finally {
      clearTimeout(timer);
      release.resolve("ok");
    }
    const reply = await retry.completion;
    assert.equal(reply.occurredAt, instant);
    const recorded = second.admissions[0].recorded;
    assert.ok(recorded && Number.isSafeInteger(recorded));
    assert.deepEqual(reply.replyToMessageRef, receipt.messageRef);
    await second.close();
    const last = await open();
    last.resume();
    assert.deepEqual(await last.openConversation(chat.ref).readMessages(), [
      receipt.message,
      reply,
    ]);
    assert.equal(last.admissions[0].state, "completed");
    assert.equal(last.admissions[0].recorded, recorded);
    assert.equal(calls, 1);
    await last.close();
    // A pack may explicitly select a non-owner session. Its grants must survive.
    sources.set(
      "fixture.rbel.md",
      sources.get("fixture.rbel.md")! +
        "\n\n```rbel code=assistant-session\n(set hello/session (cwr/open--session hello/graph 'assistant 'assistant/codex))\n```\n",
    );
    const assistant = await open();
    await assert.rejects(assistant.createConversation(), /permission-denied/);
    await assert.rejects(
      assistant.openConversation().sendMessage("no"),
      /permission-denied/,
    );
  } finally {
    release.resolve("ok");
    await runtime?.close();
    rmSync(dir, { recursive: true });
  }
});
