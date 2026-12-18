// Scripted app-server for the queued adapter restart check.
import { TextLineStream } from "jsr:@std/streams@1/text-line-stream";
const root = Deno.env.get("CODEX_HOME")!;
const send = (value: unknown) => console.log(JSON.stringify(value));
const threadId = "fixture", turnId = "turn";
function finish() {
  send({
    method: "turn/completed",
    params: { threadId, turn: { id: turnId, status: "completed" } },
  });
}
let context = "";
for await (
  const line of Deno.stdin.readable.pipeThrough(new TextDecoderStream())
    .pipeThrough(new TextLineStream())
) {
  const { method, id, params, result } = JSON.parse(line);
  Deno.writeTextFileSync(root + "/events", line + "\n", { append: true });
  switch (method) {
    case "initialize":
      send({ id, result: { ready: true } });
      break;
    case "initialized":
      break;
    case "thread/start":
    case "thread/resume":
      if (method === "thread/resume" && params.threadId !== threadId) {
        throw Error("Wrong thread");
      }
      send({
        id,
        result: {
          thread: { id: Deno.env.get("WRONG") === "yes" ? "wrong" : threadId },
        },
      });
      break;
    case "thread/inject_items":
      context = params.items[1].output;
      send({ id, result: { ok: true } });
      break;
    case "turn/start": {
      send({ id, result: { turn: { id: turnId } } });
      if (params.input.length) {
        if (!params.input[0].text.includes("legacy question")) {
          throw Error("Missing legacy question");
        }
        send({
          method: "item/completed",
          params: {
            threadId,
            turnId,
            item: { type: "agentMessage", text: "legacy reply" },
          },
        });
        finish();
      } else {
        const text = context.includes("second question")
          ? "second reply"
          : "first reply";
        send({
          id: 1,
          method: "item/tool/call",
          params: {
            threadId,
            turnId,
            callId: "call",
            tool: "cwr_reply",
            arguments: { text },
          },
        });
      }
      break;
    }
    case undefined:
      if (!result.success) throw Error("Reply rejected");
      finish();
      break;
    default:
      throw Error("Unexpected method " + method);
  }
}
