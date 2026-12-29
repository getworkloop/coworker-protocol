import { DatabaseSync } from "node:sqlite";
import assert from "node:assert/strict";
import { startTestRoom } from "./test_room.ts";
Deno.env.set("TEAMWORKLOOP_INTENTS", "1");
Deno.env.delete("TEAMWORKLOOP_UUID_REFS");
const root = Deno.makeTempDirSync();
const create = "cwr_create_intent",
  link = "cwr_link_intent",
  trace = "cwr_trace_intent";
type Room = Awaited<
  ReturnType<typeof startTestRoom>
>["a"]["conversations"][number];
async function call(room: Room, name: string, args: Record<string, unknown>) {
  const post = await room.sendMessage(
    "@assistant objective " + JSON.stringify([name, args]),
  );
  const reply = JSON.parse((await post.completion).text);

  return reply;
}
try {
  const first = await startTestRoom(root, false, undefined, false);
  let parent: string, child: string, post: string, aside: string, edge: string;
  try {
    const room = await first.a.createChannel!(
      "#coworkers",
      crypto.randomUUID(),
    );
    await room.sendMessage("delegate once");
    await room.sendMessage("Lunch at noon");
    const invocation =
      (await call(room, "cwr_navigate_conversation", {})).conversation;
    const page = await call(room, "cwr_browse_conversation", {
      conversation_ref: invocation.conversation_ref,
    });
    post = page.results.find((x: { text: string }) =>
      x.text === "delegate once"
    ).message_ref;
    aside = page.results.find((x: { text: string }) =>
      x.text === "Lunch at noon"
    ).message_ref;
    const seed = { text: "Engineering", request_id: "root" };
    parent = (await call(room, create, seed)).results[0].intent_ref;
    assert.match(parent, /\/intents\//);
    assert.equal(
      (await call(room, create, seed)).results[0].intent_ref,
      parent,
    );
    assert.equal(
      (await call(room, create, { ...seed, text: "conflict" })).success,
      false,
    );
    const args = {
      text: "Traceable delegation",
      request_id: "child",
      parent_ref: parent,
      revision: 1,
    };
    assert.equal(
      (await call(room, create, { ...args, revision: 2 })).success,
      false,
    );
    child = (await call(room, create, args)).results[0].intent_ref;
    edge = (await call(room, link, {
      intent_ref: child,
      revision: 1,
      message_ref: post,
      request_id: "edge",
    })).results[0].advance_ref;
    assert.match(edge, /\/advances\//);
  } finally {
    await first.close();
  }
  const second = await startTestRoom(root, false, undefined, false);
  try {
    const room = second.a.conversations.find((c) => c.title === "#coworkers")!;
    // Only the root ref crosses into the new discussion.
    const other = await second.a.createChannel!(
      "#elsewhere",
      crypto.randomUUID(),
    );
    const down = (await call(other, trace, { ref: parent })).results;
    assert.equal(down.length, 2);
    assert.equal(down[1].intent_ref, child);
    const contribution =
      (await call(other, trace, { ref: down[1].intent_ref })).results[1];
    assert.equal(contribution.message_ref, post);
    assert.equal(contribution.advance_ref, edge);
    assert.equal(
      (await call(other, "cwr_resolve_ref", { ref: contribution.message_ref }))
        .results[0].text,
      "delegate once",
    );
    const up = (await call(room, trace, { ref: post })).results;
    assert.deepEqual(up, [contribution]);
    // A conversation can include unrelated posts. Keep the original citation.
    assert.notEqual(aside, post);
    assert.deepEqual((await call(other, trace, { ref: aside })).results, up);
    assert.equal(up[0].parent_ref, parent);
    assert.equal(
      (await call(room, link, {
        intent_ref: child,
        revision: 1,
        message_ref: post,
        request_id: "edge",
      })).results[0].advance_ref,
      edge,
    );
    assert.deepEqual(
      (await call(room, trace, { ref: contribution.conversation_ref })).results,
      up,
    );
    assert.equal(
      (await call(other, link, {
        intent_ref: child,
        revision: 1,
        message_ref: post,
        request_id: "wrong-room",
      })).success,
      false,
    );
    const guest = second.b.conversations.find((c) => c.title === "#coworkers")!;
    assert.equal(
      (await call(guest, create, { text: "Denied", request_id: "no" })).success,
      false,
    );
    console.log(
      "PASS hosted objective round trip, revision, authorization and retry",
    );
  } finally {
    await second.close();
  }
  // Narrow only the assertion on the stopped disposable graph. Both
  // endpoints stay readable. The preceding, wider version must stay hidden.
  const db = new DatabaseSync(root + "/room/launch.sqlite");
  try {
    const commits = db.prepare(
      "select entry from log where position>1 order by position",
    ).all().flatMap(({ entry }) => {
      const value = JSON.parse(String(entry));
      return value[1][1] === "batch" ? value.slice(2) : [value];
    });
    const stamp = ["integer", String(Number(commits.at(-1)[2][1]) + 1)];
    const assertion = commits.flatMap((c) => c[3].slice(1)).find((r) =>
      r[1][2]?.[1] === "advance"
    );
    assert(assertion);
    const i = assertion[3].findIndex((item: string[]) => item[1] === "dan");
    assert(i > 0);
    assertion[3].splice(i, 1);
    assertion[2] = stamp;
    db.prepare("insert into log(entry) values (?)").run(
      JSON.stringify([
        "list",
        ["symbol", "commit"],
        stamp,
        ["list", assertion],
        null,
      ]),
    );
  } finally {
    db.close();
  }
  const third = await startTestRoom(root, false, undefined, false);
  try {
    const room = third.a.conversations.find((c) => c.title === "#coworkers")!;
    assert.deepEqual((await call(room, trace, { ref: post })).results, []);
    const rows = (await call(room, trace, { ref: child })).results;
    assert.equal(rows.length, 1);
    assert.equal(rows[0].relation, "self");
    console.log("PASS hidden assertion in both directions after replay");
  } finally {
    await third.close();
  }
} finally {
  Deno.removeSync(root, { recursive: true });
}
