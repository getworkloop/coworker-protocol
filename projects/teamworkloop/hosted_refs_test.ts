import { strict as assert } from "node:assert";
import { bindPage, resolveFields } from "./hosted_refs.ts";
import type { DiscoveryPage } from "./worker_transport.ts";

const base = "cwp://com.example/graphs/g7";
const message = base + "/messages/3087";
const branch = base + "/conversations/3099";

Deno.test("published message and branch round trip without changing IDs or cursor", () => {
  assert.deepEqual(resolveFields(base, { ref: message }), { message_id: 3087 });
  assert.deepEqual(resolveFields(base, { ref: branch }), {
    conversation_id: 3099,
  });
  const page: DiscoveryPage = [
    ["conversation", [["conversation_id", 3099], [
      "parent_conversation_id",
      1887,
    ], ["source_message_id", 3087]]],
    ["results", [[["conversation_id", 1887], ["message_id", 3087]]]],
    ["next", [["conversation_id", 1887]]],
  ];
  const original = structuredClone(page);
  assert.deepEqual(bindPage(undefined, page), original);
  const parent = base + "/conversations/1887";
  assert.deepEqual(bindPage(base, page), [
    ["conversation", [
      ["conversation_id", 3099],
      ["parent_conversation_id", 1887],
      ["source_message_id", 3087],
      ["conversation_ref", branch],
      ["parent_conversation_ref", parent],
      ["source_message_ref", message],
    ]],
    ["results", [[["conversation_id", 1887], ["message_id", 3087], [
      "conversation_ref",
      parent,
    ], ["message_ref", message]]]],
    original[2],
  ]);
  assert.equal(bindPage(base, null), null);
});

Deno.test("reject unbound, foreign, ambiguous and noncanonical targets", () => {
  assert.equal(resolveFields(undefined, { ref: message }), undefined);
  assert.equal(
    resolveFields(base, { ref: message, conversation_id: 1887 }),
    undefined,
  );
  for (
    const ref of [
      message.replace("g7", "g8"),
      message.replace("g7", "g70"),
      "~@/messages/3087",
      message + "?x",
      branch + "#x",
      branch + "/",
      null,
      3087,
      ...["0", "01", "-1", "9007199254740992", "1.0", "1\n", "../3087"].map(
        (id) => base + "/messages/" + id,
      ),
    ]
  ) {
    assert.equal(resolveFields(base, { ref }), undefined);
  }
});
