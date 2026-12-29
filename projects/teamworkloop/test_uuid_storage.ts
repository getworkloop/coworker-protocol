// Run after building rbel-log. Simulate a committed operation whose reply
// never reached the client, including a legacy-only interval between hosts.
import assert from "node:assert/strict";
import { join } from "node:path";
import { DatabaseSync } from "node:sqlite";
import { UuidRefs } from "./uuid_refs.ts";
import { type Project, projectView } from "./project_view.ts";
import { readCall, storeCommand } from "./wire.ts";

const project = import.meta.dirname!;
const root = Deno.makeTempDirSync();
let dir = join(root, "first");
Deno.mkdirSync(dir);
const base = "cwp://com.example/graphs/g7";
let path = join(dir, "launch.sqlite");
async function store(...commands: string[]) {
  const result = new Deno.Command(
    join(project, "../rbel-log/target/debug/rbel-log"),
    {
      args: ["--project", project, path, "assistant"],
      stdin: "piped",
      stdout: "piped",
      stderr: "piped",
    },
  ).spawn();

  const writer = result.stdin.getWriter();
  await writer.write(new TextEncoder().encode(commands.join("\n") + "\n"));
  await writer.close();
  const output = await result.output();
  assert(output.success, new TextDecoder().decode(output.stderr));
  return new TextDecoder().decode(output.stdout).trim().split("\n").slice(1)
    .map((line) => readCall(line));
}
function head() {
  const db = new DatabaseSync(path, { readOnly: true });
  try {
    return db.prepare("SELECT max(position) AS n FROM log").get()?.n;
  } finally {
    db.close();
  }
}
try {
  using lock = Deno.openSync(join(dir, "host.lock"), {
    append: true,
    create: true,
  });
  assert(lock.tryLockSync(true));
  const send = '(send "randall" "post" "hello" 1 1)';
  const create = '(create "randall" "branch" "refs" 1 2)';
  const ask = '(ask "randall" "delegate" "@assistant check" 4 3)';
  await store(send, create);
  const before = head();
  const migrated = UuidRefs.migrate(dir, base);
  assert.equal(head(), before);
  assert.equal(migrated.lookup("messages", base + "/messages/2"), 2);
  assert.equal(migrated.lookup("conversations", base + "/conversations/4"), 4);
  const graph = migrated.graphRef;
  const post = migrated.ref("messages", 2);
  const branch = migrated.ref("conversations", 4);
  migrated.close();
  // No registry call for the new post before restart.
  await store(ask);
  const committed = head();
  // Simulate losing the acknowledgement and relocating the whole closed store.
  lock.unlockSync();
  const next = join(root, "second");
  Deno.renameSync(dir, next);
  dir = next;
  path = join(dir, "launch.sqlite");
  using nextLock = Deno.openSync(join(dir, "host.lock"), { append: true });
  assert(nextLock.tryLockSync(true));
  const recovered = UuidRefs.open(dir, base);
  assert.equal(recovered.lookup("messages", base + "/messages/6"), 6);
  const source = recovered.ref("messages", 6);
  const db = new DatabaseSync(path, { readOnly: true });
  const persisted = db.prepare(
    "SELECT id FROM uuid_claims WHERE collection='invocations' AND local_key='6'",
  ).get();
  db.close();
  assert(persisted);
  const invocation = recovered.ref("invocations", 6);
  assert.equal(invocation, graph + "/invocations/" + persisted.id);
  recovered.close();
  const [postRetry, branchRetry, askRetry, conflict, jobs] = await store(
    send,
    create,
    ask,
    send.replace("hello", "changed"),
    "(jobs)",
  );
  assert.deepEqual(postRetry, ["send", "replay", ["launch", "message", 2]]);
  assert.equal(branchRetry[1], 4);
  assert.deepEqual(askRetry, ["ask", "replay", ["launch", "message", 6]]);
  assert.deepEqual(conflict, ["send", "conflict"]);
  assert.equal(jobs.length, 2);
  assert.equal(head(), committed);
  using replay = UuidRefs.open(dir, base);
  assert.equal(replay.graphRef, graph);
  assert.equal(replay.ref("messages", 2), post);
  assert.equal(replay.ref("conversations", 4), branch);
  assert.equal(replay.ref("messages", 6), source);
  assert.equal(replay.ref("invocations", 6), invocation);
  console.log(
    "PASS legacy inventory, relocation, restart, one job, unchanged log, stable retry refs and changed-input conflict",
  );
  // The host alone holds the store. No private room invitation goes to Dan.
  const members = new Map([["dan", "participate" as const]]);
  const project: Project = {
    graphRef: "cwp://01940000-0000-7000-8000-000000000001",
    conversations: new Set([branch]),
    members,
  };
  const postRow = (row: unknown) => {
    assert(Array.isArray(row));
    const [author, text, , ref] = row;
    assert(
      typeof author === "string" && typeof text === "string" &&
        ref[1] === "message",
    );
    return { author, text, id: Number(ref[2]) };
  };
  const history = async (member: string, conversation: number) => {
    const [result] = await store(
      storeCommand(["history", { member, conversation }]),
    );
    assert.equal(result[0], "messages");
    return result.slice(1).map(postRow);
  };
  const dan = projectView(replay, () => project, "dan", {
    history,
    async send(member, conversation, text) {
      const [result] = await store(
        storeCommand(["send", member, "project-reply", text, conversation, 4]),
      );
      assert.equal(result[0], "send");
      const delivery = result.slice(1).find((row) =>
        Array.isArray(row) && row[0] === member
      );
      assert(Array.isArray(delivery));
      return postRow(delivery[1]);
    },
  });
  assert.deepEqual(dan.list(), [branch]);
  assert.equal(await dan.resolve(graph), undefined);
  assert.equal(await dan.resolve(replay.ref("conversations", 1)), undefined);
  assert.equal(await dan.resolve(post), undefined);
  assert.deepEqual(await dan.resolve(source), {
    author: "randall",
    text: "@assistant check",
    conversationRef: branch,
    messageRef: source,
  });
  const reply = await dan.send(branch, "Reviewed");
  assert(reply);
  members.delete("dan");
  assert.equal(await dan.resolve(source), undefined);
  assert.equal(await dan.resolve(branch), undefined);
  assert.equal(await dan.send(branch, "Denied"), undefined);
  const ownerRoom = replay.lookup("conversations", branch);
  assert(typeof ownerRoom === "number");
  const ownerRows = await history("randall", ownerRoom);
  assert.deepEqual(
    ownerRows.map(
      (row) => [row.author, row.text, replay.ref("messages", row.id)],
    ),
    [
      ["randall", "@assistant check", source],
      ["dan", "Reviewed", reply.messageRef],
    ],
  );
  console.log(
    "PASS shared project read and reply, private parent hidden, revocation and owner bookmarks",
  );
} finally {
  Deno.removeSync(root, { recursive: true });
}
