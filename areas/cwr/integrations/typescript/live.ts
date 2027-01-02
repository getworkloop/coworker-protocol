import { observeCodex } from "./context_metrics.ts";
import { now } from "../../../rbel/integrations/typescript/mod.ts";
import { formatTime } from "./clock.ts";
import assert from "node:assert/strict";
import {
  entry,
  files,
  wasm,
} from "../../../rbel/integrations/typescript/fixture.ts";
import { denoSubprocessHost } from "../../../rbel/integrations/typescript/deno_subprocess.ts";
import { CWR, type Message } from "./mod.ts";

const subprocess = observeCodex(
  denoSubprocessHost((program, args) =>
    [
      "codex",
      "/Applications/ChatGPT.app/Contents/Resources/codex-cli/bin/codex",
    ]
      .includes(program) &&
    args.length === 1 && args[0] === "app-server"
  ),
);
const runtime = await CWR.create(wasm, {
  sources: files,
  capabilities: { subprocess, now, "format-time": formatTime },
});
try {
  const conversation = await runtime.loadPack(entry, "hello");
  assert.deepEqual(await conversation.readMessages(), []);
  const reader = conversation.events().getReader();
  const observed: Message[] = [];
  try {
    for (
      const text of [
        "Remember the word kestrel. Reply only with OK.",
        "Which word did I ask you to remember? Reply with that word only.",
      ]
    ) {
      const receipt = await conversation.sendMessage(text);
      const post = receipt.message;
      assert.deepEqual((await reader.read()).value, post);
      observed.push(post);
      assert.deepEqual(await conversation.readMessages(), observed);
      const reply = await receipt.completion;
      assert.equal(post.text, text);
      assert.equal(post.authorRef, "you");
      assert.equal(post.replyToMessageRef, null);
      assert.equal(reply.authorRef, "assistant");
      assert.deepEqual(reply.replyToMessageRef, post.ref);
      assert.deepEqual((await reader.read()).value, reply);
      observed.push(reply);
    }
    assert.match(observed[3].text, /kestrel/i);
    assert.equal(new Set(observed.map((m) => JSON.stringify(m.ref))).size, 4);
    assert.deepEqual(observed, await conversation.readMessages());
  } finally {
    await reader.cancel();
  }
} finally {
  await runtime.close();
}
console.log(
  "Two turns, four linked messages, history and recall verified. Runtime closed.",
);
