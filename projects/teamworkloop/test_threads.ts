import { connectRoom } from "./remote.ts";
import { TextLineStream } from "jsr:@std/streams@1/text-line-stream";
const root = Deno.makeTempDirSync(), folder = root + "/room";
const check = (ok: unknown, msg: string) => {
  if (!ok) throw Error(msg);
};
Deno.writeTextFileSync(
  root + "/codex",
  `#!/bin/sh
exec deno run -A "${import.meta.dirname}/fake_codex.ts" "$@"
`,
  { mode: 0o700 },
);
async function start() {
  const host = new Deno.Command(Deno.execPath(), {
    args: [
      "run",
      "-A",
      import.meta.dirname + "/io.ts",
      "chat",
      "host",
      folder,
      "--port",
      "0",
      "--assistant",
    ],
    env: {
      TEAMWORKLOOP_CODEX_HOME: root,
      PATH: root + ":" + Deno.env.get("PATH"),
    },
    stdout: "piped",
  }).spawn();
  const lines = host.stdout.pipeThrough(new TextDecoderStream()).pipeThrough(
    new TextLineStream(),
  ).getReader();
  const port = Number((await lines.read()).value?.split(" ").at(-1));
  const open = (name: string) =>
    connectRoom(folder + "/" + name + ".invite", "127.0.0.1", port);
  const stop = async () => {
    host.kill();
    await host.status;
    await lines.cancel();
  };
  try {
    const a = await open("randall"), b = await open("dan");
    return {
      a,
      b,
      open,
      async close() {
        await a.close();
        await b.close();
        await stop();
      },
    };
  } catch (e) {
    await stop();
    throw e;
  }
}
try {
  let sharedThread = "";
  let pair = await start();
  try {
    const { a, b } = pair;
    const channel = a.conversations[1];
    const report = await channel.sendMessage("Motherboard outage");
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
    const answer = await (await thread.sendMessage(
      "@assistant record our agreement to fallback",
    )).completion;
    check(answer.text === "Reviewed the launch.", "reply");
    const prompt = () => Deno.readTextFileSync(root + "/last");
    const first = JSON.parse(prompt()).threadId;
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
    sharedThread = JSON.parse(prompt()).threadId;
    await peer.sendMessage("Motherboard fallback failed");
    await (await thread.sendMessage("@assistant status?")).completion;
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
    check(
      await a.createConversation("Nested", thread.ref[2]).then(
        () => false,
        () => true,
      ),
      "one level",
    );
    check(
      await channel.rename("Invalid").then(() => false, () => true),
      "channel rename",
    );
    await thread.rename("Incident");
    await thread.rename("Follow-up");
    check((await create()).title === "Follow-up", "retry preserves rename");
    check(peer.title === "Follow-up", "peer rename");
    await peer.archive();
    check(
      await peer.sendMessage("late").then(() => false, () => true),
      "closed",
    );
  } finally {
    await pair.close();
  }
  pair = await start();
  try {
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
    slow.onProgress((source, text) => {
      if (text === "Checking…") update.resolve(source);
    });
    const first = await slow.sendMessage(body);
    check(first.message.text === body, "long multiline input");
    check(await update.promise === first.message.ref[2], "linked progress");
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
      }
      const original = (await pair.a.conversations[1].readMessages())[0];
      check(
        await newcomer.createConversation(
          "Hidden",
          pair.a.conversations[1].ref[2],
          original.ref[2],
        ).then(() => false, () => true),
        "inaccessible source",
      );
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
