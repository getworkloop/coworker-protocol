import { strict as assert } from "node:assert";
import { bindPage, RefTurn, resolveFields } from "./hosted_refs.ts";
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

import { UuidRefs } from "./uuid_refs.ts";
import { deliveryPlan, toolVersion } from "./codex_checkpoint.ts";

Deno.test("UUID projection, canonical retries, opaque continuation and stop after reopen", () => {
  const folder = Deno.makeTempDirSync();
  try {
    const root = "cwp://01940000-0000-7000-8000-000000000001";
    const room = root + "/conversations/01940000-0000-7000-8000-000000000002";
    const note = root + "/messages/01940000-0000-7000-8000-000000000003";
    const refs = UuidRefs.migrate(folder, base, [{
      collection: "conversations",
      key: 1887,
      ref: room,
    }, { collection: "messages", key: 3087, ref: note }], root);
    const turn = new RefTurn(refs);
    const search = "cwr_search_conversations";
    const resolve = "cwr_resolve_ref";
    const query = "refs";
    for (const ref of [message, note, "cwp://" + note.split("/").at(-1)]) {
      assert.deepEqual(turn.fields(resolve, { ref }), { message_id: 3087 });
    }
    for (
      const args of [
        { ref: note, checkpoint_ref: "checkpoint" },
        { ref: note, conversation_id: 1887 },
        { ref: note.replace("0001/", "0009/") },
        { ref: note.replace("/messages/", "@1/messages/") },
        { ref: note.replace("messages", "conversations") },
      ]
    ) assert.equal(turn.fields(resolve, args), undefined);
    const create = "cwr_create_branch";
    const branchArgs = {
      conversation_ref: room,
      message_ref: note,
      text: "refs",
      request_id: "branch-example",
    };
    for (
      const invalid of [
        { message_ref: room },
        { message_id: 3087 },
        { conversation_ref: note },
        { message_ref: 3087 },
        { checkpoint_ref: "test" },
      ]
    ) {
      assert.equal(
        turn.fields(create, { ...branchArgs, ...invalid }),
        undefined,
      );
    }
    assert.deepEqual(turn.fields(create, branchArgs), {
      conversation_id: 1887,
      message_id: 3087,
      text: "refs",
      request_id: "branch-example",
    });
    const next = [["conversation_id", 1887], ["message_id", 3087], [
      "offset",
      384,
    ]] as [string, number][];
    const page = turn.page(search, { query }, [["results", []], [
      "next",
      next,
    ]])!;
    assert(!JSON.stringify(page).includes("_id"));
    const cursor = page[1][1]![0][1];
    assert.equal(typeof cursor, "string");
    assert.deepEqual(turn.fields(search, { query, cursor }), {
      query,
      ...Object.fromEntries(next),
    });
    assert.equal(turn.fields(search, { query: "other", cursor }), undefined);
    assert.equal(turn.fields("cwr_list_conversations", { cursor }), undefined);
    assert.equal(
      new RefTurn(refs).fields(search, { query, cursor }),
      undefined,
    );
    const result = turn.page("cwr_send_message", {}, [["results", [[
      ["conversation_id", 1887],
      ["message_id", 3087],
      ["status", "pending"],
    ]]]])!;
    const rows = result[0];
    assert(rows[0] === "results");
    const pending = Object.fromEntries(rows[1][0]);
    assert.equal(pending.message_ref, "cwp://" + note.split("/").at(-1));
    assert.equal(pending.conversation_ref, "cwp://" + room.split("/").at(-1));
    refs.close();
    using reopened = UuidRefs.open(folder, base);
    const retry = new RefTurn(reopened);
    const stop = {
      conversation_ref: room,
      invocation_ref: pending.invocation_ref,
      request_id: "cancel",
    };
    assert.deepEqual(retry.fields("cwr_stop_invocation", stop), {
      conversation_id: 1887,
      message_id: 3087,
      request_id: "cancel",
    });
    assert.equal(
      retry.fields("cwr_stop_invocation", { ...stop, invocation_ref: note }),
      undefined,
    );
    const byMessage = {
      conversation_ref: room,
      message_ref: note,
      request_id: "cancel",
    };
    assert.deepEqual(
      retry.fields("cwr_stop_invocation", byMessage),
      retry.fields("cwr_stop_invocation", stop),
    );
    assert.equal(
      retry.fields("cwr_stop_invocation", { ...byMessage, ...stop }),
      undefined,
    );
    assert.equal(retry.page(resolve, {}, null), null);
  } finally {
    Deno.removeSync(folder, { recursive: true });
  }
});

Deno.test("schema change preserves replay and upgrades only on a fresh mention", () => {
  const uuid = Deno.env.get("TEAMWORKLOOP_UUID_REFS") !== "0";
  const state = {
    id: "thread",
    protocol: "cwr" as const,
    through: 4,
    tools: toolVersion(true, true, !uuid),
  };
  assert.deepEqual(deliveryPlan(state, 4, true, true), [4, "resume"]);
  assert.deepEqual(deliveryPlan(state, 0, true, true), [4, "defer"]);
  assert.deepEqual(deliveryPlan(state, 5, true, true), [0, "upgrade"]);
});

Deno.test("shared graph names are exact, unambiguous and resolve-only", () => {
  const folder = Deno.makeTempDirSync();
  try {
    using refs = UuidRefs.open(folder, base);
    const canonical = refs.ref("messages", 5);
    refs.configureNames([["~@/test", canonical]]);
    const target = refs.graphRef + "/messages/" + canonical.slice(6);
    const name = "~@/types/policy";
    const turn = new RefTurn(refs);
    const resolve = (ref: string) => turn.fields("cwr_resolve_ref", { ref });
    assert.equal(resolve(name), undefined);
    refs.configureNames([[name, target]]);
    assert.deepEqual(resolve(name), { message_id: 5 });
    assert.equal(refs.lookup("messages", name), undefined);
    assert.equal(
      turn.fields("cwr_create_branch", {
        conversation_ref: refs.ref("conversations", 1),
        message_ref: name,
        text: "test",
        request_id: "one",
      }),
      undefined,
    );
    const reserved = "~@/messages/aaaaaaaa-aaaa-7aaa-aaaa-aaaaaaaaaaaa";
    for (
      const path of [
        "~cwp",
        "~engineering/types/policy",
        "~@/",
        "~@/Types/policy",
        "~@/types//policy",
        "~@/types/../policy",
        name + "/",
        name + "#x",
        "~@/types/%70olicy",
        reserved,
        reserved + "/child",
      ]
    ) {
      assert.throws(() => refs.configureNames([[path, target]]));
      assert.equal(resolve(path), undefined);
    }
    for (
      const invalid of [
        null,
        {},
        [name],
        [[name]],
        [[name, target], [name, target]],
        [[name, target], ["~@/types", target]],
        [["~@/types", target], [name, target]],
      ]
    ) assert.throws(() => refs.configureNames(invalid));
    for (
      const ref of [
        name,
        message,
        target.replace(refs.graphRef, "~@"),
        target.replace(refs.graphRef, refs.graphRef + "@1"),
        target.replace(
          refs.graphRef,
          "cwp://aaaaaaaa-aaaa-7aaa-aaaa-aaaaaaaaaaaa",
        ),
        target.replace("/messages/", "/conversations/"),
        reserved.replace("~@", refs.graphRef),
        refs.ref("actors", "assistant"),
      ]
    ) assert.throws(() => refs.configureNames([[name, ref]]));
    assert.deepEqual(resolve(name), { message_id: 5 });
    refs.configureNames([]);
    assert.equal(resolve(name), undefined);
    assert.deepEqual(resolve(target), { message_id: 5 });
  } finally {
    Deno.removeSync(folder, { recursive: true });
  }
});
