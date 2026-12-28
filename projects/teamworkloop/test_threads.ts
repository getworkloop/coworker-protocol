import { strict as assert } from "node:assert";
import { checkpoint } from "./codex_checkpoint.ts";
import { startTestRoom } from "./test_room.ts";
// Keep exercising the previous numeric tool contract for older hosts.
// test_uuid_tools.ts exercises the default contract.
Deno.env.set("TEAMWORKLOOP_UUID_REFS", "0");
const root = Deno.makeTempDirSync(), folder = root + "/room";
const check = (ok: unknown, msg: string) => {
  if (!ok) throw Error(msg);
};
const start = () => startTestRoom(root);
try {
  let read = 0, postedAt = 0;
  let sharedThread = "";
  let pair = await start();
  try {
    const { a, b } = pair;
    assert.deepEqual(a.conversations.map((c) => c.title), ["#general"]);
    assert.deepEqual(b.conversations.map((c) => c.title), ["#general"]);
    check(
      a.capabilities?.[0] === "capabilities-v1" &&
        a.capabilities.includes("create-channel"),
      "runtime capabilities",
    );
    if (!a.createChannel || !b.createChannel) {
      throw Error("missing channel support");
    }
    const channel = await a.createChannel("#customer-success", "success");
    await a.createChannel("#engineering", "engineering");
    check(
      channel.capabilities?.join(",") === "CHANNEL,attach,start-branch",
      "channel actions",
    );
    const created = await a.createChannel("#incident-response", "channel-1");
    check(
      !created.parent && created.title === "#incident-response",
      "top-level channel",
    );
    check(
      (await a.createChannel("#incident-response", "channel-1")).ref[2] ===
        created.ref[2],
      "channel replay",
    );
    for (const title of ["#incident-response", "#general", "#bad name"]) {
      await b.createChannel(title, crypto.randomUUID()).then(
        () => {
          throw Error("accepted duplicate or invalid name");
        },
        () => {},
      );
    }
    check(
      b.conversations.some((c) =>
        c.ref[2] === created.ref[2] && c.title === created.title
      ),
      "channel visible to peer",
    );
    const child = await b.createConversation("Plan", created.ref[2]);
    check(child.parent === created.ref[2], "new channel accepts branches");
    const report = await channel.sendMessage("Motherboard outage");
    read = report.messageRef[2];
    postedAt = report.message.occurredAt ?? 0;
    check(postedAt > 0, "host publication time");
    // Wait for the silent delivery before sending any mention.
    const deadline = Date.now() + 10000;
    while (
      !Array.from(Deno.readDirSync(root)).some((f) =>
        f.name.startsWith("thread-") &&
        Deno.readTextFileSync(root + "/" + f.name).includes(
          "Motherboard outage",
        )
      )
    ) {
      check(Date.now() < deadline, "missing silent delivery");
      await new Promise((resolve) => setTimeout(resolve, 50));
    }
    check(
      !Array.from(Deno.readDirSync(root)).some((f) => f.name === "last"),
      "ordinary post started inference",
    );
    const secondDevice = await pair.open("dan");
    try {
      const remote = secondDevice.conversations[1];
      const changed = Promise.withResolvers<void>();
      const update = () => {
        if (
          remote.readPosition?.() === read &&
          b.conversations[1].readPosition?.() === read
        ) changed.resolve();
      };
      remote.onReadPosition(update);
      b.conversations[1].onReadPosition(update);
      await b.conversations[1].readThrough!(read);
      const timeout = setTimeout(
        () => changed.reject(Error("read update timeout")),
        10000,
      );
      try {
        await changed.promise;
      } finally {
        clearTimeout(timeout);
      }
      check(
        remote.readPosition?.() === read &&
          b.conversations[1].readPosition?.() === read,
        "read on both devices",
      );
      check(
        channel.readPosition?.() === 0,
        "sender cannot see reader position",
      );
      const denied = await remote.readThrough!(read + 999).then(
        () => false,
        () => true,
      );
      check(denied, "invalid read position rejected");
      await remote.readThrough!(read);
    } finally {
      await secondDevice.close();
    }
    const create = () =>
      a.createConversation(
        "Motherboard SEV",
        channel.ref[2],
        report.messageRef[2],
        "retry",
      );
    const thread = await create();
    check(await create() === thread, "replay");
    const peer = b.conversations.find((c) => c.ref[2] === thread.ref[2])!;
    check(peer.sourceId === report.messageRef[2], "source");
    check(thread.announcementId === 0, "no announcement yet");
    const announcement = await channel.sendMessage(
      `Started thread Motherboard SEV (conversation/${thread.ref[2]})`,
      "retry",
    );
    const race = await channel.sendMessage("Concurrent start");
    const join = (client: typeof a, name: string) =>
      client.createConversation(
        name,
        channel.ref[2],
        race.messageRef[2],
        "branch:" + name,
      );
    const [left, right] = await Promise.all([
      join(a, "Left"),
      join(b, "Right"),
    ]);
    check(left.ref[2] === right.ref[2], "one default branch per source");
    check((await join(b, "Right")) === right, "shared branch replay");

    await channel.sendMessage(
      `Started thread Other (conversation/${thread.ref[2]})`,
    );
    check(
      (await create()).announcementId === announcement.messageRef[2],
      "receipt",
    );
    const other = () =>
      a.createConversation(
        "Other",
        channel.ref[2],
        report.messageRef[2],
        "other",
      );
    const unrelated = await other();
    await channel.sendMessage(
      `Started thread Different (conversation/${unrelated.ref[2]})`,
      "other",
    );
    check((await other()).announcementId === 0, "unrelated receipt");
    await b.conversations[2].sendMessage("Unrelated instruction ZYX987");
    await peer.sendMessage("I agree to fallback");
    const question = await thread.sendMessage(
      "@assistant record our agreement to fallback",
    );
    const answer = await question.completion;
    check(answer.text === "Reviewed the launch.", "reply");
    const prompt = () => Deno.readTextFileSync(root + "/last");
    const first = JSON.parse(prompt()).threadId;
    const invocation = () => JSON.parse(prompt()).input.invocation;
    const branch = {
      graph: a.graphId,
      coworker: "assistant",
      conversation_id: thread.ref[2],
      title: thread.title,
      message_id: question.messageRef[2],
      trigger: "mention",
      parent: {
        conversation_id: channel.ref[2],
        title: channel.title,
        message_id: report.messageRef[2],
      },
    };
    assert.deepEqual(invocation(), branch);
    check(
      prompt().includes("I agree") && !prompt().includes("ZYX987"),
      "thread context",
    );
    await (await b.conversations[2].sendMessage(
      "@assistant Motherboard mitigation?",
    )).completion;
    check(
      JSON.parse(prompt()).threadId !== first && prompt().includes("ZYX987") &&
        !prompt().includes("fallback"),
      "isolated threads",
    );
    assert.equal(invocation().conversation_id, b.conversations[2].ref[2]);
    assert.equal(invocation().title, b.conversations[2].title);
    assert.equal(invocation().parent, undefined);
    sharedThread = JSON.parse(prompt()).threadId;
    const saved = checkpoint(folder, b.conversations[2].ref[2]);
    check(
      saved?.id === sharedThread && saved?.protocol === "cwr" &&
        saved.reply === "Reviewed the launch.",
      "checkpoint stores only the CWR reply",
    );
    await peer.sendMessage("Motherboard fallback failed");
    await thread.rename("Incident");
    await thread.rename("Follow-up");
    check((await create()).title === "Follow-up", "retry preserves rename");
    check(peer.title === "Follow-up", "peer rename");
    await thread.setSummary("[Guide](guide.md)", 0);
    const again = await peer.sendMessage("@assistant status?");
    await again.completion;
    assert.deepEqual(invocation(), {
      ...branch,
      summary: "[Guide](guide.md)",
      title: "Follow-up",
      message_id: again.messageRef[2],
    });
    check(
      JSON.parse(prompt()).threadId === first &&
        prompt().includes("fallback failed") &&
        prompt().split("I agree").length === 2 &&
        !("history" in JSON.parse(prompt()).input),
      "resume with new messages",
    );
    check(
      await a.createConversation("Other", channel.ref[2], 0, "retry").then(
        () => false,
        () => true,
      ),
      "conflicting id",
    );
    const nested = await a.createConversation("Nested", thread.ref[2]);
    check(nested.parent === thread.ref[2], "nested branch");
    check(
      await channel.rename("Invalid").then(() => false, () => true),
      "channel rename",
    );
    check(
      peer.capabilities?.join(",") === "BRANCH,attach,rename,start-branch",
      "open branch actions",
    );
    await peer.archive();
    check(
      peer.capabilities?.join(",") === "BRANCH,rename",
      "archiving withdraws attachments",
    );
    check(
      await peer.sendMessage("late").then(() => false, () => true),
      "closed",
    );
  } finally {
    await pair.close();
  }
  pair = await start();
  try {
    check(
      pair.b.conversations.filter((c) =>
        c.title === "#incident-response" && !c.parent
      ).length === 1,
      "channel persisted",
    );
    check(
      pair.b.conversations[1].readPosition?.() === read,
      "restart restores only valid reads",
    );
    check(
      (await pair.b.conversations[1].readMessages()).find((m) =>
        m.ref[2] === read
      )?.occurredAt === postedAt,
      "stable publication time",
    );
    const chats = pair.b.conversations.filter((c) => c.title === "Follow-up");
    check(chats.length === 1 && chats[0].archived, "recovery");
    const channel = pair.b.conversations[2];
    const failed = await (await channel.sendMessage("@assistant fail"))
      .completion;
    check(failed.text.includes("mention me again"), "failure reply");
    const retry = await (await channel.sendMessage("@assistant retry"))
      .completion;
    check(
      retry.text === "Reviewed the launch." &&
        Deno.readTextFileSync(root + "/last").includes("ZYX987"),
      "recover history after worker failure",
    );
    const sourcePosts = await pair.b.conversations[1].readMessages();
    check(
      chats[0].announcementId === sourcePosts[1].ref[2],
      "announcement after restart",
    );
    const messages = await chats[0].readMessages();
    check(
      messages.length === 6 &&
        messages[2].replyToMessageRef?.[2] === messages[1].ref[2],
      "reply",
    );
  } finally {
    await pair.close();
  }
  pair = await start();
  try {
    const [slow, fast] = pair.a.conversations;
    const body = "@assistant\n" + "  text\t🌏\n".repeat(1200) + "end";
    const update = Promise.withResolvers<number>();
    const activity: unknown[] = [];
    slow.onProgress((source, text, detail) => {
      if (detail !== undefined) activity.push([source, text, detail]);
      if (text === "Checking…") update.resolve(source);
    });
    const first = await slow.sendMessage(body);
    check(first.message.text === body, "long multiline input");
    check(await update.promise === first.message.ref[2], "linked progress");
    check(
      JSON.stringify(activity) === JSON.stringify([
        [first.message.ref[2], "Command running", [
          1,
          "command",
          "Command",
          "running",
          null,
        ]],
        [first.message.ref[2], "Command failed", [
          1,
          "command",
          "Command",
          "failed",
          2,
        ]],
      ]),
      "only sanitized activity for the matching turn: " +
        JSON.stringify(activity),
    );
    const queued = await slow.sendMessage("@assistant next");
    const independent = await fast.sendMessage("@assistant other");
    const winner = await Promise.race([
      independent.completion,
      queued.completion,
    ]);
    check(
      winner.replyToMessageRef?.[2] === independent.message.ref[2],
      "parallel across threads only",
    );
    Deno.writeTextFileSync(root + "/release", "");
    check(
      (await first.completion).text === body,
      "untruncated multiline output",
    );
    check(
      (await queued.completion).replyToMessageRef?.[2] ===
        queued.message.ref[2],
      "queued reply",
    );
    check(
      !(await slow.readMessages()).some((m) => m.text === "Checking…"),
      "progress is transient",
    );
  } finally {
    await pair.close();
  }
  let cancelled = 0;
  pair = await start();
  try {
    const [room, other] = pair.a.conversations;
    const observer = pair.b.conversations[0];
    const working = Promise.withResolvers<number>();
    room.onProgress((id, text) => {
      if (text === "Holding") working.resolve(id);
    });
    const seen = new Set<number>();
    observer.onStopped((id) => seen.add(id));
    const held = await room.sendMessage("@assistant hold");
    const ended = held.completion.catch(() => null);
    cancelled = await working.promise;
    check(room.pendingSources().includes(cancelled), "live pending source");
    const reconnect = await pair.open("randall");
    try {
      check(
        reconnect.conversations[0].pendingSources().includes(cancelled),
        "pending after reconnect",
      );
    } finally {
      await reconnect.close();
    }
    const queued = await room.sendMessage("@assistant never run");
    const removed = queued.completion.catch(() => null);
    check(
      !await observer.stopResponse!(cancelled, "forbidden"),
      "only requester may stop",
    );
    check(
      !await other.stopResponse!(cancelled, "wrong-room"),
      "conversation scoped",
    );
    check(
      await room.stopResponse!(queued.message.ref[2], "queue"),
      "stop queued",
    );
    check(await removed === null, "queue rejected");
    check(
      !await room.stopResponse!(cancelled, "queue"),
      "cannot reuse a stop receipt on another source",
    );
    check(await room.stopResponse!(cancelled, "stop"), "stop active");
    check(await ended === null, "stopped response");
    check(await room.stopResponse!(cancelled, "stop"), "retry stop");
    const next = await room.sendMessage("@assistant continue");
    await next.completion;
    check(
      !JSON.parse(Deno.readTextFileSync(root + "/last")).seen.includes(
        "never run",
      ),
      "cancelled prompt was injected",
    );
    check(
      !await room.stopResponse!(next.message.ref[2], "late"),
      "completed reply wins",
    );
    check(
      seen.has(cancelled) && seen.has(queued.message.ref[2]),
      "observer saw both stops",
    );
    check(
      Deno.readTextFileSync(root + "/interrupt").length,
      "worker interrupted",
    );
  } finally {
    await pair.close();
  }
  pair = await start();
  try {
    const room = pair.a.conversations[0];
    const seen = new Set<number>();
    room.onStopped((id) => seen.add(id));
    check(seen.has(cancelled), "stop survived restart");
    check(
      !await room.stopResponse!(cancelled, "queue"),
      "stop receipt survives restart",
    );
    check(
      !(await room.readMessages()).some((m) =>
        m.replyToMessageRef?.[2] === cancelled
      ),
      "no late reply",
    );
  } finally {
    await pair.close();
  }
  const migration = await new Deno.Command(Deno.execPath(), {
    args: [
      "run",
      "-A",
      import.meta.dirname + "/io.ts",
      "add_member",
      folder,
      "justin",
    ],
    stdout: "null",
    stderr: "inherit",
  }).output();
  check(migration.success, "membership migration");
  pair = await start();
  try {
    const newcomer = await pair.open("justin");
    try {
      for (const chat of newcomer.conversations) {
        check(!(await chat.readMessages()).length, "newcomer history");
        chat.onStopped(() => {
          throw Error("Newcomer saw a prior stop");
        });
      }
      check(
        await pair.a.conversations[0].stopResponse!(cancelled, "stop"),
        "retry after membership change",
      );
      const original = (await pair.a.conversations[1].readMessages())[0];
      check(
        await newcomer.createConversation(
          "Hidden",
          pair.a.conversations[1].ref[2],
          original.ref[2],
        ).then(() => false, () => true),
        "inaccessible source",
      );
      const branch = newcomer.conversations.find((c) =>
        c.title === "Follow-up"
      )!;
      await branch.restore();
      await (await branch.sendMessage("@assistant where did this start?"))
        .completion;
      const resumed =
        JSON.parse(Deno.readTextFileSync(root + "/last")).input.invocation;
      assert.equal(resumed.title, "Follow-up");
      assert.equal(
        resumed.parent.conversation_id,
        pair.a.conversations[1].ref[2],
      );
      assert.equal(resumed.parent.message_id, undefined);
      const result = await (await newcomer.conversations[2].sendMessage(
        "@assistant Motherboard mitigation?",
      )).completion;
      const last = JSON.parse(Deno.readTextFileSync(root + "/last"));
      check(
        result.text === "Reviewed the launch." &&
          last.threadId === sharedThread && last.input.author === "justin" &&
          last.seen.split("ZYX987").length === 2,
        "trusted member shares existing Codex memory",
      );
    } finally {
      await newcomer.close();
    }
  } finally {
    await pair.close();
  }
  console.log(
    "Passed two-client incident, thread isolation, archive and restart",
  );
} finally {
  Deno.removeSync(root, { recursive: true });
}
