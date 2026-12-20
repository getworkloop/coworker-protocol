import { startTestRoom } from "./test_room.ts";

const root = Deno.makeTempDirSync();
const command = "@publisher check-publication";
const main = "a".repeat(40), live = "b".repeat(40);
const stub = (name: string, value: string) =>
  Deno.writeTextFileSync(
    root + "/" + name,
    `#!/bin/sh
echo '${value}'
`,
    { mode: 0o700 },
  );
function check(ok: unknown, label: string) {
  if (!ok) throw Error(label);
}
const start = () => startTestRoom(root, false, true);
try {
  stub("git", main);
  stub("curl", main);
  let room = await start();
  try {
    const a = room.a.conversations[1], b = room.b.conversations[1];
    check(room.a.capabilities?.includes("check-publication"), "missing action");
    const sent = await b.sendMessage(command, "first");
    const reply = await sent.completion;
    check(
      reply.authorRef === "publisher" &&
        reply.replyToMessageRef?.[2] === sent.messageRef[2] &&
        reply.text === `coworkerprotocol.org matches main at ${main}.`,
      "linked match",
    );
    stub("curl", live);
    const diff = await (await a.sendMessage(command, "second")).completion;
    check(
      diff.text === `Revisions differ. Live ${live}, main ${main}.`,
      "mismatch",
    );
    stub("curl", "bad revision");
    const failure = await (await b.sendMessage(command, "third")).completion;
    check(
      failure.text === "Publisher couldn't verify the release. Try again.",
      "failure",
    );
    const ordinary = await a.sendMessage(command + " --deploy", "plain");
    check(
      (await ordinary.completion).authorRef === "randall",
      "unexpected command",
    );
    const assistant =
      await (await a.sendMessage("@assistant publication", "ask")).completion;
    check(assistant.text === command, "assistant request");
    for (let i = 0; i < 100; i++) {
      if (
        (await b.readMessages()).some((m) =>
          m.authorRef === "publisher" &&
          m.replyToMessageRef?.[2] === assistant.ref[2]
        )
      ) break;
      await new Promise((resolve) => setTimeout(resolve, 100));
    }
    check(
      (await b.readMessages()).some((m) =>
        m.authorRef === "publisher" &&
        m.replyToMessageRef?.[2] === assistant.ref[2]
      ),
      "assistant result",
    );
    // Stop after the send is committed, while the external read is blocked.
    Deno.writeTextFileSync(root + "/curl", "#!/bin/sh\nsleep 4\nexit 1\n");
    const interrupted = await b.sendMessage(command, "interrupted");
    interrupted.completion.catch(() => {});
  } finally {
    await room.close();
  }
  stub("curl", live);
  room = await start();
  try {
    const b = room.b.conversations[1];
    const recovered = await (await b.sendMessage(command, "interrupted"))
      .completion;
    check(recovered.text.includes(live), "lost pending request");
    const replay = await (await b.sendMessage(command, "first")).completion;
    check(replay.text.includes(main), "replay lost original result");
    check(
      (await b.readMessages()).filter((m) => m.authorRef === "publisher")
        .length === 5,
      "duplicate or unexpected check",
    );
  } finally {
    await room.close();
  }
  console.log("Publisher passed");
} finally {
  Deno.removeSync(root, { recursive: true });
}
