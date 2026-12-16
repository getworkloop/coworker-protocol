import { TextLineStream } from "jsr:@std/streams@1/text-line-stream";
const root = Deno.env.get("CODEX_HOME")!;
const send = (value: unknown) => console.log(JSON.stringify(value));
let count = 0;
if (Deno.args[0] !== "app-server") throw Error("Expected app-server");
for await (
  const line of Deno.stdin.readable.pipeThrough(new TextDecoderStream())
    .pipeThrough(new TextLineStream())
) {
  const { id, method, params } = JSON.parse(line);
  if (method === "initialize") send({ id, result: {} });
  if (method === "thread/start") {
    if (params.approvalPolicy !== "never" || params.sandbox !== "read-only") {
      throw Error("unsafe policy");
    }
    Deno.writeTextFileSync(root + "/request", params.developerInstructions);
    send({ id, result: { thread: { id: String(++count) } } });
  }
  if (method === "turn/start") {
    const { threadId, input } = params;
    if (JSON.parse(input[0].text).current.text === "@assistant fail") {
      Deno.exit(1);
    }
    Deno.writeTextFileSync(
      root + "/last",
      JSON.stringify({ threadId, ...JSON.parse(input[0].text) }),
    );
    if (
      Deno.args.includes("block") &&
      !await Deno.stat(root + "/continue").then(() => true, () => false)
    ) continue;
    Deno.writeTextFileSync(root + "/calls", "done\n", { append: true });
    send({ id, result: { turn: { id: String(id) } } });
    send({
      method: "item/completed",
      params: {
        threadId,
        turnId: String(id),
        item: { type: "agentMessage", text: "Reviewed the launch." },
      },
    });
    send({
      method: "turn/completed",
      params: { threadId, turn: { id: String(id), status: "completed" } },
    });
  }
}
