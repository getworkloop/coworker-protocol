import { createResponder } from "./mod.ts";
const respond = createResponder({
  dbPath: Deno.makeTempFileSync(),
  rbel: Deno.args[0],
  enabled: true,
});
try {
  for (
    const [i, text] of [
      "I’m showing Acme our product on Friday. What should I prepare?",
      "Remember this objective for me. Have a five-minute Acme demo ready by Friday.",
    ].entries()
  ) {
    let parts = 0;
    const answer = await respond({
      graphId: "test",
      conversationId: "demo",
      messageId: String(i),
      text,
      disclosure: true,
    }, () => parts++);
    console.log({ parts, ...answer });
    if (
      answer.status !== "answered" || parts < 2 ||
      (i === 0 && !answer.text?.includes("Acme")) ||
      (i === 1 && answer.intent?.deadline !== "Friday")
    ) throw Error("Inspect response");
  }
} finally {
  await respond.close();
}
