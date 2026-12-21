import { startTestRoom } from "./test_room.ts";

const root = Deno.makeTempDirSync();
const log: string[] = [];
try {
  const pair = await startTestRoom(root, false, (line) => log.push(line));
  try {
    const chat = pair.a.conversations[0];
    const held = await chat.sendMessage("@assistant\nprivate");
    const queued = await chat.sendMessage("@assistant delay");
    // Keep the second mention queued past the ten-second snapshot.
    await new Promise((resolve) => setTimeout(resolve, 10_500));
    Deno.writeTextFileSync(root + "/release", "");
    await Promise.all([held.completion, queued.completion]);
  } finally {
    await pair.close();
  }
  const rows = log.filter((line) => line.includes('"mention-latency"')).map(
    (line) => JSON.parse(line),
  );
  console.log(rows);
  const completed = rows.filter((row) => row.outcome !== "waiting");
  const [first, second] = completed;
  const waiting = rows.filter((row) =>
    row.outcome === "waiting" && row.source === second?.source
  );
  if (
    waiting.length !== 1 || waiting[0].pickupMs !== undefined ||
    completed.length !== 2 || first.busy || first.outcome !== "commentary" ||
    first.source === second.source || !second.busy || second.active !== 1 ||
    second.outcome !== "reply" || !(second.pickupMs >= 10_000 &&
      second.sentMs >= second.pickupMs && second.ackMs >= second.sentMs &&
      second.elapsedMs - second.ackMs >= 450) ||
    /private|@assistant|Checking|Reviewed/.test(JSON.stringify(rows))
  ) {
    throw Error("Wrong latency breakdown");
  }
} finally {
  Deno.removeSync(root, { recursive: true });
}
