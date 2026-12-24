import { strict as assert } from "node:assert";
import { DatabaseSync } from "node:sqlite";
import { inspect } from "./status.ts";
import { startTestRoom } from "./test_room.ts";

const root = Deno.makeTempDirSync(), other = Deno.makeTempDirSync();
const folder = root + "/room";
// Allow for two cold hosts and a restart. The drain waits below have their own deadlines.
const deadline = setTimeout(() => {
  throw Error("Drain test timed out");
}, 120000);
const cli = (...args: string[]) =>
  new Deno.Command(Deno.execPath(), {
    args: ["run", "-A", import.meta.dirname + "/status.ts", folder, ...args],
  }).output();
const decode = (bytes: Uint8Array) =>
  JSON.parse(new TextDecoder().decode(bytes));
function blobs() {
  const db = new DatabaseSync(folder + "/launch.sqlite", { readOnly: true });
  try {
    return db.prepare("SELECT hash,content FROM attachments ORDER BY hash")
      .all();
  } finally {
    db.close();
  }
}
const files = (
  data: string,
): [string, string, string][] => [[
  "drain.bin",
  "application/octet-stream",
  data,
]];
function position() {
  const db = new DatabaseSync(folder + "/launch.sqlite", { readOnly: true });
  try {
    return db.prepare("SELECT max(position) AS n FROM log").get()!.n;
  } finally {
    db.close();
  }
}

try {
  const first = await startTestRoom(root, "control");
  let accepted = 0;
  try {
    const second = await startTestRoom(other, true);
    try {
      await assert.rejects(inspect(other + "/room", "drain"));
      const room = first.a.conversations[0];
      const peer = first.b.conversations[0];
      const working = Promise.withResolvers<number>();
      room.onProgress((id, text) => {
        if (text === "Holding") working.resolve(id);
      });
      const held = await room.sendMessage("@assistant hold");
      const stopped = assert.rejects(held.completion, /stopped/);
      const source = await working.promise;
      const queued = await room.sendMessage("@assistant next", "queued");
      const upload = await room.sendMessage(
        "ordinary delivery",
        "upload",
        undefined,
        files("AQID"),
      );
      let original = blobs();
      assert.equal(original.length, 1);
      const checkClosedUploads = async () => {
        await assert.rejects(
          room.sendMessage("different", "retry", undefined, files("BAUG")),
          /maintenance/,
        );
        await assert.rejects(
          room.sendMessage(
            "ordinary delivery",
            "upload",
            undefined,
            files("BAUG"),
          ),
          /Conflicting/,
        );
        const retry = await room.sendMessage(
          "ordinary delivery",
          "upload",
          undefined,
          files("AQID"),
        );
        assert.equal(retry.messageRef[2], upload.messageRef[2]);
        assert.equal(
          await first.b.readFile!(1, upload.messageRef[2], 0),
          "AQID",
        );
        assert.deepEqual(blobs(), original);
      };
      // An earlier accepted send is waiting for a durable commit when the
      // operator arrives. Drain must wait for the store acknowledgement.
      const db = new DatabaseSync(folder + "/launch.sqlite");
      db.exec("BEGIN IMMEDIATE");
      const writing = room.sendMessage("committing");
      await new Promise((resolve) => setTimeout(resolve, 200));
      const request = cli("drain");
      await new Promise((resolve) => setTimeout(resolve, 300));
      db.exec("ROLLBACK");
      db.close();
      await writing;
      const drain = await request;
      assert.equal(drain.success, true, new TextDecoder().decode(drain.stderr));
      const busy = decode(drain.stdout);
      assert.equal(busy.state, "draining");
      assert.equal(busy.pendingWritesAtConnect, 1);
      assert.equal(busy.pendingWrites, 0);
      assert.equal((await inspect(folder, "drain")).drainId, busy.drainId);
      assert.equal(busy.durableJobs, 2);
      assert.equal(busy.waitingDeliveries, 1);
      assert.equal(busy.frozenPosition, null);
      await checkClosedUploads();
      await assert.rejects(first.open("dan"));
      await assert.rejects(room.sendMessage("unsaved", "later"), /maintenance/);
      await assert.rejects(
        first.a.createChannel!("#test", "edit"),
        /maintenance/,
      );
      await assert.rejects(room.setSummary("Paused", 0), /maintenance/);
      await assert.rejects(room.setIntent([], 0), /maintenance/);
      await assert.rejects(room.readThrough!(source), /maintenance/);
      assert.equal(await peer.stopResponse!(source, "forbidden"), false);
      const timeout = await cli("wait", "500");
      assert.equal(timeout.code, 1);
      assert.equal(decode(timeout.stdout).activeMentions, 1);
      assert.equal((await inspect(folder)).state, "draining");
      assert.equal((await inspect(folder, "resume")).state, "running");
      const saved = await room.sendMessage("unsaved", "later");
      accepted = saved.messageRef[2];
      const racing = room.sendMessage("race", "race", undefined, files("BwgJ"))
        .then(() => true, (e) => {
          assert.match(e.message, /maintenance/);
          return false;
        });
      const again = await inspect(folder, "drain");
      assert.equal(again.state, "draining");
      assert.notEqual(again.drainId, busy.drainId);
      const won = await racing;
      original = blobs();
      assert.equal(original.length, 1 + Number(won));
      await second.a.conversations[0].sendMessage("independent");
      Deno.writeTextFileSync(root + "/hold-interrupt", "");
      assert.equal(await room.stopResponse!(source, "stop"), true);
      await stopped;
      const interrupted = await inspect(folder);
      assert.equal(interrupted.interruptedSlots, 1);
      assert.equal(interrupted.state, "draining");
      Deno.removeSync(root + "/hold-interrupt");
      const reply = await queued.completion;
      assert.equal(reply.replyToMessageRef?.[2], queued.messageRef[2]);
      const done = await cli("wait", "10000");
      assert.equal(done.success, true, new TextDecoder().decode(done.stderr));
      const frozen = decode(done.stdout);
      assert.equal(frozen.state, "drained");
      assert.equal(frozen.drainId, again.drainId);
      for (
        const key of [
          "durableJobs",
          "activeSlots",
          "waitingDeliveries",
          "pendingWrites",
        ]
      ) assert.equal(frozen[key], 0, key);
      const end = position();
      assert.ok(Number(end) > 0);
      assert.equal(frozen.frozenPosition, end);
      await checkClosedUploads();
      await assert.rejects(first.open("dan"));
      await assert.rejects(room.sendMessage("frozen"), /maintenance/);
      await assert.rejects(room.readMetadata(), /maintenance/);
      await assert.rejects(room.readIntent(), /maintenance/);
      await assert.rejects(room.readThrough!(accepted), /maintenance/);
      assert.equal(await room.stopResponse!(source, "frozen"), false);
      assert.equal(
        (await room.sendMessage("unsaved", "later")).messageRef[2],
        accepted,
      );
      const replay = await room.sendMessage("@assistant next", "queued");
      assert.equal((await replay.completion).ref[2], reply.ref[2]);
      assert.equal((await inspect(folder, "drain")).frozenPosition, end);
      assert.equal(position(), end);
      await second.a.conversations[0].sendMessage("independent again");
      const resumed = await inspect(folder, "resume");
      assert.equal(resumed.state, "running");
      assert.equal(resumed.frozenPosition, null);
      const rejoined = await first.open("dan");
      await rejoined.close();
      assert.equal(
        (await room.sendMessage("unsaved", "later")).messageRef[2],
        accepted,
      );
      const history = await room.readMessages();
      assert.equal(
        history.filter((m) => m.text === "race").length,
        Number(won),
      );
      assert.equal(history.filter((m) => m.text === "unsaved").length, 1);
      assert.equal(
        history.filter((m) => m.replyToMessageRef?.[2] === source).length,
        0,
      );
      assert.equal(
        history.filter((m) => m.replyToMessageRef?.[2] === queued.messageRef[2])
          .length,
        1,
      );
      const savedUpload = await room.sendMessage(
        "different",
        "retry",
        undefined,
        files("BAUG"),
      );
      assert.equal(
        await first.b.readFile!(1, savedUpload.messageRef[2], 0),
        "BAUG",
      );
      assert.equal(blobs().length, 2 + Number(won));
      await inspect(folder, "drain");
      assert.equal((await cli("wait", "10000")).success, true);
    } finally {
      await second.close();
    }
  } finally {
    await first.close();
  }
  const restarted = await startTestRoom(root, "control");
  try {
    const room = restarted.a.conversations[0];
    assert.equal(
      (await room.sendMessage("unsaved", "later")).messageRef[2],
      accepted,
    );
    assert.equal(
      (await room.readMessages()).filter((m) => m.text === "unsaved").length,
      1,
    );
  } finally {
    await restarted.close();
  }
  console.log("Drain and resume passed");
} finally {
  clearTimeout(deadline);
  Deno.removeSync(root, { recursive: true });
  Deno.removeSync(other, { recursive: true });
}
