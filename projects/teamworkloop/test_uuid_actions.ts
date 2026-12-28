import assert from "node:assert/strict";
import { startTestRoom } from "./test_room.ts";
import { printValue, readValue } from "./wire.ts";
const root = Deno.makeTempDirSync();
Deno.env.delete("TEAMWORKLOOP_UUID_REFS");
try {
  Deno.writeTextFileSync(root + "/capture-action", "");
  const pair = await startTestRoom(root);
  try {
    const channel = pair.a.conversations[0];
    const invoke = async (
      address = "",
      input: Record<string, unknown> = {},
    ) => {
      Deno.writeTextFileSync(
        root + "/action",
        printValue([address, Object.entries(input)]),
      );
      const answer =
        await (await channel.sendMessage("@assistant test participant action"))
          .completion;
      assert.equal(answer.text, "Action complete");
      return Object.fromEntries(
        readValue<[string, unknown][]>(
          Deno.readTextFileSync(root + "/action-result"),
        ),
      );
    };
    const offers = await invoke();
    assert.equal(offers.status_code, 200);
    const rows = (offers.result as [string, unknown][][]).map((row) =>
      Object.fromEntries(row)
    );
    const add = rows.find((r) =>
      r.address === "@assistant--add--intent_bullet"
    )!;
    assert.match(add.action_ref as string, /\/actions\//);
    const { conversation_ref } =
      JSON.parse(Deno.readTextFileSync(root + "/last")).input.invocation;
    const request = {
      conversation_ref,
      revision: 0,
      section: "Purpose",
      text: "Test",
    };
    const added = await invoke(add.action_ref as string, request);
    assert.equal(added.status_code, 200, JSON.stringify(added));
    const { bullet_ref } = Object.fromEntries(
      added.result as [string, string][],
    );
    assert.match(bullet_ref, /\/bullets\//);
    const intent = await invoke("@assistant--read--conversation_intent", {
      conversation_ref,
    });
    assert.equal(
      Object.fromEntries(intent.result as [string, string[][]][]).bullets[0][0],
      bullet_ref,
    );
    assert.equal(
      (await invoke("@assistant--remove--intent_bullet", {
        conversation_ref,
        revision:
          Object.fromEntries(added.result as [string, number][]).revision,
        bullet_ref,
      })).status_code,
      200,
    );
    assert.equal(
      (await invoke("@assistant--read--conversation_intent", {
        conversation: 1,
      })).status_code,
      400,
    );
    const receipt = await invoke("@scheduler--create--schedule", {
      due_ms: 4102444800000,
      instruction: "test",
    });
    assert.equal(receipt.status_code, 200, JSON.stringify(receipt));
    const { schedule_ref } = Object.fromEntries(
      receipt.result as [string, string][],
    );
    assert.match(schedule_ref, /\/schedules\//);
    const list = await invoke("@scheduler--list--schedules");
    assert.deepEqual(
      Object.fromEntries(list.result as [string, string[][]][]).schedules[0]
        .slice(0, 2),
      [conversation_ref, schedule_ref],
    );
    assert.equal(
      (await invoke("@scheduler--cancel--schedule", { schedule_ref }))
        .status_code,
      200,
    );
    console.log(
      "PASS list actions, invoke by ref, add, read, remove and reject numeric conversation",
    );
  } finally {
    await pair.close();
  }
} finally {
  Deno.removeSync(root, { recursive: true });
}
