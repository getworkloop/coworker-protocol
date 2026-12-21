import { startTestRoom } from "./test_room.ts";
import { activityNote } from "./activity.ts";
const root = Deno.makeTempDirSync();
const expected = [
  "work-v1",
  1,
  "Reading the request.",
  "Agent task completed",
  "Agent task completed",
  "Command completed",
  "Checking the review.",
];
let saved: string | undefined;
let burstHistory: string | undefined;
for (const state of ["running", "failed", "stopped", "private"]) {
  const result = activityNote([1, "command", "private", state, 2], new Date(0));
  const wanted = ["failed", "stopped"].includes(state)
    ? "00:00:00 UTC · Command " + state
    : "";
  if (result !== wanted) throw Error("Unexpected activity note");
}
const check = (work: unknown) => {
  if (!Array.isArray(work)) throw Error("Missing history");
  const normalized = work.map((entry) =>
    typeof entry === "string"
      ? entry.replace(/^\d\d:\d\d:\d\d UTC · /, "")
      : entry
  );
  if (
    JSON.stringify(normalized) !== JSON.stringify(expected) ||
    !work[3].includes(" UTC · ") || (saved && saved !== JSON.stringify(work))
  ) {
    throw Error("Bad work history: " + JSON.stringify(work));
  }
};
try {
  const pair = await startTestRoom(root);
  try {
    const chat = pair.a.conversations[0];
    const seen: unknown[] = [];
    chat.onProgress((_source, text, detail) => seen.push([text, detail]));
    const reply = await (await chat.sendMessage("@assistant review with help"))
      .completion;
    if (
      seen.filter((row) => Array.isArray(row) && row[1]?.[1] === "coworker")
        .length !== 1
    ) throw Error("Expected exactly one live handoff");
    if (reply.text !== "Reviewed the launch.") {
      throw Error("Missing final reply");
    }
    check(reply.work);
    saved = JSON.stringify(reply.work);
    if (JSON.stringify(seen).includes("private")) {
      throw Error("Private activity leaked");
    }
    const next = await (await chat.sendMessage("@assistant another"))
      .completion;
    if (next.work) throw Error("Stale work");
    const burst = await (await chat.sendMessage("@assistant many tools"))
      .completion;
    const rows = burst.work;
    burstHistory = JSON.stringify(rows);
    if (
      !Array.isArray(rows) || rows.length !== 34 ||
      rows[2] !== "Earlier updates omitted." ||
      !rows.slice(3).every((row) => row.endsWith("Command failed"))
    ) throw Error("Bad activity bound: " + JSON.stringify(rows));
  } finally {
    await pair.close();
  }
  const reopened = await startTestRoom(root);
  try {
    const history = await reopened.b.conversations[0].readMessages();
    const replies = history.filter((m) => m.work);
    if (
      replies.length !== 2 || JSON.stringify(replies[1].work) !== burstHistory
    ) throw Error("Expected both saved histories");
    check(replies[0].work);
  } finally {
    await reopened.close();
  }
} finally {
  Deno.removeSync(root, { recursive: true });
}
