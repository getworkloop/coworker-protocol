import { cpSync } from "node:fs";
import { startTestRoom } from "./test_room.ts";
const root = Deno.makeTempDirSync();
function check(ok: unknown, label: string) {
  if (!ok) throw Error(label);
}
const image =
  "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==";
const binary = new Uint8Array(1024 * 1024).fill(42).toBase64();
const files: [string, string, string][] = [["one.png", "image/png", image], [
  "report.bin",
  "application/octet-stream",
  binary,
]];
try {
  let room = await startTestRoom(root);
  let id = 0;
  try {
    const chat = await room.a.loadPack();
    const sent = await chat.sendMessage(
      "Look here",
      "attachment",
      undefined,
      files,
    );
    id = sent.messageRef[2];
    check(sent.message.files?.length === 2, "manifest");
    const replay = await chat.sendMessage(
      "Look here",
      "attachment",
      undefined,
      files,
    );
    check(replay.messageRef[2] === id, "retry");
    check(
      await chat.sendMessage(
        "Look here",
        "attachment",
        undefined,
        files.slice(1),
      ).then(() => false, () => true),
      "changed files",
    );
    await room.a.close();
    check(await room.b.readFile!(1, id, 0) === image, "sender offline");
    const branch = await room.b.createConversation("Review", 1, id);
    check(
      await room.b.readFile!(branch.ref[2], id, 0).then(
        () => false,
        () => true,
      ),
      "wrong source",
    );
    await (await branch.sendMessage("@assistant inspect")).completion;
    const injection = JSON.parse(Deno.readTextFileSync(root + "/injected"));
    const history = injection.items[0];
    const url = "data:image/png;base64," + image;
    check(
      injection.thread ===
          JSON.parse(Deno.readTextFileSync(root + "/last")).threadId &&
        history.role === "user" && history.content.length === 2 &&
        history.content[0].type === "input_text" &&
        history.content[1].type === "input_image" &&
        history.content[1].image_url === url,
      "branch context",
    );
    await (await branch.sendMessage(
      "@assistant inspect again",
      "direct",
      undefined,
      files,
    )).completion;
    const input = JSON.parse(Deno.readTextFileSync(root + "/direct"));
    check(
      input.length === 2 && input[0].type === "text" &&
        input[1].type === "image" && input[1].url === url,
      "mention",
    );
  } finally {
    await room.close();
  }
  const migrate = await new Deno.Command(Deno.execPath(), {
    args: [
      "run",
      "-A",
      import.meta.dirname + "/io.ts",
      "add_member",
      root + "/room",
      "justin",
    ],
  }).spawn().status;
  check(migrate.success, "migration");
  // Restore a stopped graph in a different location with a fresh listener.
  // Rotate the sender's invitation before the restored host loads its roster.
  const restored = root + "/restore";
  cpSync(root + "/room", restored + "/room", { recursive: true });
  const invitation = restored + "/room/randall.invite";
  Deno.copyFileSync(invitation, restored + "/room/old.invite");
  const ticket = JSON.parse(Deno.readTextFileSync(invitation));
  ticket.token = crypto.getRandomValues(new Uint8Array(32)).toHex();
  Deno.writeTextFileSync(invitation, JSON.stringify(ticket));
  room = await startTestRoom(restored);
  try {
    check(
      await room.b.readFile!(1, id, 1) === binary,
      "migration preserved blob",
    );
    check(
      await room.open("old").then(async (client) => {
        await client.close();
        return false;
      }, () => true),
      "revoked invitation",
    );
    const branch = room.b.conversations.find((chat) => chat.sourceId === id);
    check(
      branch &&
        await room.b.readFile!(branch.parent!, branch.sourceId!, 0) === image,
      "restored branch source",
    );
    const late = await room.open("justin");
    try {
      check(
        await late.readFile!(1, id, 0).then(() => false, () => true),
        "saved link bypassed history",
      );
      const post = await (await room.b.loadPack()).sendMessage(
        "New",
        "visible",
        undefined,
        files,
      );
      check(
        await late.readFile!(1, post.messageRef[2], 0) === image,
        "visible after join",
      );
    } finally {
      await late.close();
    }
  } finally {
    await room.close();
  }
  console.log("Attachment checks passed");
} finally {
  Deno.removeSync(root, { recursive: true });
}
