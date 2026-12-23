import { printValue } from "./wire.ts";
import { startTestRoom } from "./test_room.ts";
import { WorkerTransport } from "./worker_transport.ts";
import { MentionTiming } from "./latency.ts";

// A failure while preparing an image must not look like a sent turn.
async function checkAttachmentFailure(folder: string) {
  const timing = new MentionTiming(1, 1, 0, false);
  const failure = Error("Attachment unavailable");
  const request = JSON.stringify({
    method: "turn/start",
    params: { image_url: { attachment: "hash" } },
  });
  const client = new WorkerTransport(
    folder,
    false,
    () => {
      throw Error("Unexpected send");
    },
    () => Promise.resolve(null),
    () => {},
    () => Promise.resolve(`(write ${printValue(request)})`),
    () => {
      throw failure;
    },
    () => Promise.reject(Error("Unexpected discovery")),
  );
  try {
    await client.deliver(
      [folder, 1, 1, "", "", "", [], ["", "", "", null, null, 1, [[
        "image",
        "image/png",
        "1",
        "hash",
      ]]]],
      () => {},
      timing,
    );
    throw Error("Expected attachment failure");
  } catch (error) {
    if (error !== failure || timing.sentMs !== undefined) throw error;
  } finally {
    clearTimeout(timing.timer);
  }
}

const root = Deno.makeTempDirSync();
const log: string[] = [];
try {
  await checkAttachmentFailure(root);
  Deno.env.delete("TEAMWORKLOOP_MENTION_TIMING");
  Deno.env.set("TEAMWORKLOOP_SETUP_SOCKET", root + "/unused.sock");
  Deno.env.delete("TEAMWORKLOOP_SETUP_OPERATORS");
  const pair = await startTestRoom(root, false, (line) => log.push(line));
  try {
    const chat = pair.a.conversations[0];
    // Both replies bypass Codex. Neither should still be waiting ten seconds later.
    const schedule = await chat.sendMessage(
      "@assistant every hour, check the build",
    );
    const setup = await chat.sendMessage("@assistant set up customer Example");
    if (
      !(await schedule.completion).text.startsWith(
        "Scheduled @assistant every hour",
      ) ||
      !(await setup.completion).text.startsWith(
        "Only configured delivery operators",
      )
    ) {
      throw Error("Expected local replies");
    }
    const held = await chat.sendMessage("@assistant\nprivate");
    const queued = await chat.sendMessage("@assistant delay");
    const cancelled = await chat.sendMessage("@assistant never run");
    const stopped = cancelled.completion.catch(() => null);
    if (
      !await chat.stopResponse!(cancelled.message.ref[2], "cancel") ||
      await stopped !== null
    ) {
      throw Error("Expected queued cancellation");
    }
    // Keep the second mention queued past the ten-second snapshot.
    await new Promise((resolve) => setTimeout(resolve, 10_500));
    Deno.writeTextFileSync(root + "/release", "");
    const [, reply] = await Promise.all([held.completion, queued.completion]);
    if (reply.text !== "Reviewed the launch.") throw Error("Lost reply");
    const failed = await (await chat.sendMessage("@assistant fail")).completion;
    if (!failed.text.includes("mention me again")) {
      throw Error("Expected retry");
    }
  } finally {
    await pair.close();
  }
  const rows = log.filter((line) => line.includes('"mention-latency"')).map(
    (line) => JSON.parse(line),
  );
  console.log(rows);
  const completed = rows.filter((row) => row.outcome !== "waiting");
  const first = completed.find((row) => row.outcome === "commentary");
  const replies = completed.filter((row) => row.outcome === "reply");
  const second = replies.find((row) => row.sentMs !== undefined);
  const local = replies.filter((row) => row.sentMs === undefined);
  const stopped = completed.find((row) => row.outcome === "stopped");
  const failed = completed.find((row) => row.outcome === "failed");
  const waiting = rows.filter((row) =>
    row.outcome === "waiting" && row.source === second?.source
  );
  if (
    waiting.length !== 1 || waiting[0].pickupMs !== undefined ||
    !stopped || stopped.pickupMs !== undefined || !failed ||
    local.length !== 2 || completed.length !== 6 || !first || !second ||
    first.busy ||
    new Set(completed.map((row) => row.source)).size !== 6 ||
    rows.some((row, i) =>
      rows.slice(0, i).some((prior) =>
        prior.source === row.source && prior.outcome !== "waiting"
      )
    ) ||
    !second.busy || second.active !== 1 ||
    !(second.pickupMs >= 10_000 &&
      second.sentMs >= second.pickupMs && second.ackMs >= second.sentMs &&
      second.elapsedMs - second.ackMs >= 450) ||
    /private|@assistant|Checking|Reviewed/.test(JSON.stringify(rows))
  ) {
    throw Error("Wrong latency breakdown");
  }
} finally {
  Deno.removeSync(root, { recursive: true });
}

const disabled = Deno.makeTempDirSync();
try {
  Deno.env.set("TEAMWORKLOOP_MENTION_TIMING", "0");
  log.length = 0;
  const pair = await startTestRoom(disabled, false, (line) => log.push(line));
  try {
    const chat = pair.a.conversations[0];
    const reply = await (await chat.sendMessage("@assistant delay")).completion;
    if (reply.text !== "Reviewed the launch.") throw Error("Lost reply");
  } finally {
    await pair.close();
  }
  if (log.some((line) => line.includes("mention-latency"))) {
    throw Error("Mention timing logged despite opt-out");
  }
} finally {
  Deno.removeSync(disabled, { recursive: true });
}
