import { readData } from "./wire.ts";
import { DatabaseSync } from "node:sqlite";
import { startTestRoom } from "./test_room.ts";

function check(ok: unknown, reason: string) {
  if (!ok) throw Error(reason);
}

const inspect = (root: string) =>
  new Deno.Command(Deno.execPath(), {
    args: ["run", "-A", import.meta.dirname + "/status.ts", root + "/room"],
  }).output();
async function status(root: string) {
  const result = await inspect(root);
  check(result.success, new TextDecoder().decode(result.stderr));
  const report = JSON.parse(new TextDecoder().decode(result.stdout));
  check(
    report.graph === Deno.realPathSync(root + "/room") &&
      report.state === "running" && report.instance,
    "identity",
  );
  return report;
}

const setting = "TEAMWORKLOOP_MAX_CONCURRENT_EXECUTIONS";
Deno.env.delete(setting);
const root = Deno.makeTempDirSync(), other = Deno.makeTempDirSync();
try {
  const first = await startTestRoom(root, true);
  let instance;
  try {
    const idle = await status(root);
    instance = idle.instance;
    const rbel = await new Deno.Command(Deno.execPath(), {
      args: [
        "run",
        "-A",
        import.meta.dirname + "/status.ts",
        "--rbel",
        root + "/room",
      ],
    }).output();
    check(
      rbel.success &&
        readData<{ instance: string }>(new TextDecoder().decode(rbel.stdout))
            .instance === instance,
      "RBel status",
    );
    check(
      idle.maxConcurrentExecutions === 4 && idle.durableJobs === 0 &&
        idle.activeSlots === 0 &&
        idle.pendingWrites === 0,
      "idle",
    );
    const room = first.a.conversations[0];
    const working = Promise.withResolvers<number>();
    room.onProgress((id, text) => {
      if (text === "Holding") working.resolve(id);
    });
    const held = await room.sendMessage("@assistant hold");
    const stopped = held.completion.catch(() => null);
    const source = await working.promise;
    const queued = await room.sendMessage("@assistant secret");
    await room.sendMessage("ordinary delivery");
    const busy = await status(root);
    check(
      busy.instance === instance && busy.activeSlots === 1 &&
        busy.activeMentions === 1 &&
        busy.queuedMentions === 1 && busy.durableJobs === 2 &&
        busy.waitingDeliveries === 1 &&
        !JSON.stringify(busy).includes("secret"),
      JSON.stringify(busy),
    );
    // Hold a write on this disposable host across the operator connection.
    const db = new DatabaseSync(root + "/room/launch.sqlite");
    db.exec("BEGIN IMMEDIATE");
    const post = room.sendMessage("blocked");
    await new Promise((resolve) => setTimeout(resolve, 200));
    // An operator can time out before a delayed sample is ready.
    const abandoned = await Deno.connect({
      transport: "unix",
      path: root + "/room/status.sock",
    });
    abandoned.close();
    const snapshot = status(root);
    await new Promise((resolve) => setTimeout(resolve, 300));
    db.exec("ROLLBACK");
    db.close();
    await post;
    const after = await snapshot;
    check(
      after.pendingWritesAtConnect === 1 && after.pendingWrites === 0,
      JSON.stringify(after),
    );
    await room.sendMessage("still accepting work");
    check(
      (await status(root)).instance === instance,
      "survived abandoned sample",
    );
    const second = await startTestRoom(other, true);
    try {
      const separate = await status(other);
      check(
        separate.instance !== instance && !separate.durableJobs &&
          !separate.activeSlots,
        "separate hosts",
      );
    } finally {
      await second.close();
    }
    Deno.writeTextFileSync(root + "/hold-interrupt", "");
    check(await room.stopResponse!(source, "stop"), "stop");
    check(await stopped === null, "cancelled");
    const interrupted = await status(root);
    check(
      interrupted.activeSlots === 1 && interrupted.interruptedSlots === 1 &&
        interrupted.activeMentions === 0 && interrupted.queuedMentions === 1 &&
        interrupted.durableJobs === 1,
      JSON.stringify(interrupted),
    );
    Deno.removeSync(root + "/hold-interrupt");
    await queued.completion;
    let done = await status(root);
    for (let i = 0; i < 20 && done.activeSlots; i++) done = await status(root);
    check(
      done.activeSlots === 0 && done.durableJobs === 0 &&
        done.waitingDeliveries === 0,
      "settled",
    );
  } finally {
    await first.close();
  }
  check(!(await inspect(root)).success, "dead host");
  // Restart with more than four slots. Fill them with separate conversations.
  const limit = 5;
  Deno.env.set(setting, String(limit));
  const restart = await startTestRoom(root, true);
  try {
    const fresh = await status(root);
    check(
      fresh.instance !== instance && fresh.maxConcurrentExecutions === limit,
      "fresh host",
    );
    const client = restart.a;
    const general = client.conversations[0];
    const held = [];
    for (let i = 0; i < limit; i++) {
      const room = await client.createChannel!(
        "#slot-" + i,
        crypto.randomUUID(),
      );
      const turn = await room.sendMessage("@assistant hold");
      held.push({
        room,
        id: turn.message.ref[2],
        done: turn.completion.catch(() => null),
      });
    }
    const next = await general.sendMessage("@assistant next");
    const full = await status(root);
    check(
      full.activeMentions === limit && full.queuedMentions === 1,
      JSON.stringify(full),
    );
    const [firstSlot, ...others] = held;
    async function release({ room, id, done }: typeof firstSlot) {
      check(await room.stopResponse!(id, crypto.randomUUID()), "release slot");
      await done;
    }
    await release(firstSlot);
    await next.completion;
    await Promise.all(others.map(release));
  } finally {
    await restart.close();
  }
  for (const value of ["0", "-1", "1.5", "bad", "9007199254740992"]) {
    const result = await new Deno.Command(Deno.execPath(), {
      args: ["run", "-A", import.meta.dirname + "/io.ts", "chat", "host"],
      env: { [setting]: value },
    }).output();
    check(
      !result.success &&
        new TextDecoder().decode(result.stderr).includes(setting),
      "expected startup error for " + value,
    );
  }
  console.log("Status passed");
} finally {
  Deno.removeSync(root, { recursive: true });
  Deno.removeSync(other, { recursive: true });
}
