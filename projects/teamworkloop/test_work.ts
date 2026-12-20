import { startTestRoom } from "./test_room.ts";
const root = Deno.makeTempDirSync();
const expected = ["work-v1", 1, "Reading the request.", "Checking the review."];
const check = (work: unknown) => {
  if (JSON.stringify(work) !== JSON.stringify(expected)) {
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
    if (JSON.stringify(seen).includes("private")) {
      throw Error("Private activity leaked");
    }
    const next = await (await chat.sendMessage("@assistant another"))
      .completion;
    if (next.work) throw Error("Stale work");
  } finally {
    await pair.close();
  }
  const reopened = await startTestRoom(root);
  try {
    const history = await reopened.b.conversations[0].readMessages();
    const replies = history.filter((m) => m.work);
    if (replies.length !== 1) throw Error("Expected one saved history");
    check(replies[0].work);
  } finally {
    await reopened.close();
  }
} finally {
  Deno.removeSync(root, { recursive: true });
}
