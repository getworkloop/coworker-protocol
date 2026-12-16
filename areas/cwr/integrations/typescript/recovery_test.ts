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
      `(load "~@/${entry}")`,
      '(set hello/model-turn (fn (k p i perform) (rbel/capability "count" "call") (perform "test" "cwr_reply" (list (list "text" "pong")))))',
      "```",
    ].join("\n"),
  );
  const dir = mkdtempSync(join(tmpdir(), "cwr-"));
  let calls = 0;
  let runtime: CWR | undefined;
  async function open() {
    runtime = await CWR.create(wasm, {
      sources,
      logRevision: "test-v1",
      paused: true,
      capabilities: {
        log: sqliteLog(join(dir, "test.db")),
        count: () => {
          calls++;
          return "ok";
        },
      },
    });
    await runtime.loadPack("fixture.rbel.md", "hello");
    return runtime;
  }
  try {
    const first = await open();
    const chat = await first.createConversation();
    const receipt = await chat.sendMessage("hello", "one");
    await first.close();
    assert.equal(calls, 0);
    const second = await open();
    const other = second.openConversation(chat.ref);
    assert.deepEqual(await other.readMessages(), [receipt.message]);
    assert.equal(second.admissions.length, 1);
    assert.equal(second.admissions[0].state, "pending");
    const retry = await other.sendMessage("hello", "one");
    assert.deepEqual(retry.messageRef, receipt.messageRef);
    await assert.rejects(other.sendMessage("changed", "one"), /Conflicting/);
    second.resume();
    const reply = await retry.completion;
    assert.deepEqual(reply.replyToMessageRef, receipt.messageRef);
    await second.close();
    const last = await open();
    last.resume();
    assert.deepEqual(await last.openConversation(chat.ref).readMessages(), [
      receipt.message,
      reply,
    ]);
    assert.equal(last.admissions[0].state, "completed");
    assert.equal(calls, 1);
  } finally {
    await runtime?.close();
    rmSync(dir, { recursive: true });
  }
});
