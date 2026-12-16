// Use one Hello Assistant thread until the host switches conversations.
// Only explicitly addressed requests enter this process. The outer host
// owns admission, recovery and the durable reply.
import { pathToFileURL } from "node:url";
import { TextLineStream } from "jsr:@std/streams@1/text-line-stream";
const root = pathToFileURL(Deno.args[0] + "/");
const load = (file: string) => import(new URL(file, root).href);
const { CWR } = await load("areas/cwr/integrations/typescript/mod.ts");
const { entry, files, wasm } = await load(
  "areas/rbel/integrations/typescript/fixture.ts",
);
const { denoSubprocessHost } = await load(
  "areas/rbel/integrations/typescript/deno_subprocess.ts",
);
const host = denoSubprocessHost((program: string, args: string[]) =>
  ["codex", "/Applications/ChatGPT.app/Contents/Resources/codex-cli/bin/codex"]
    .includes(program) &&
  args.length === 1 && args[0] === "app-server"
);
// Attach fixed excerpts to the first delivery as data. Re-encoding the full
// snapshot on every in-memory history read makes subsequent turns expensive.
let context = "";
const subprocess = Object.assign((request: string[]) => {
  const [op, pipe, data] = request;
  if (op === "write" && data.startsWith("{")) {
    const rpc = JSON.parse(data);
    if (rpc.method === "thread/start") {
      rpc.params.ephemeral = true;
      const model = Deno.env.get("TEAMWORKLOOP_CODEX_MODEL");
      if (model) rpc.params.model = model;
      return host([op, pipe, JSON.stringify(rpc)]);
    }
    if (context && rpc.method === "thread/inject_items") {
      const delivery = rpc.params.items.find((item: { type: string }) =>
        item.type === "function_call_output"
      );
      if (!delivery) throw Error("Missing CWR delivery");
      delivery.output = context + delivery.output;
      context = "";
      return host([op, pipe, JSON.stringify(rpc)]);
    }
  }
  return host(request);
}, { close: host.close });
const runtime = await CWR.create(wasm, {
  sources: files,
  capabilities: { subprocess },
});
try {
  const chat = await runtime.loadPack(entry, "hello");
  for await (
    const line of Deno.stdin.readable.pipeThrough(new TextDecoderStream())
      .pipeThrough(new TextLineStream())
  ) {
    const turn = JSON.parse(line);
    context = turn.context ?? "";
    const receipt = await chat.sendMessage(turn.question);
    const reply = await receipt.completion;
    if (context) throw Error("Missing repository context");
    if (
      reply.authorRef !== "assistant" ||
      JSON.stringify(reply.replyToMessageRef) !==
        JSON.stringify(receipt.messageRef)
    ) throw Error("Unexpected reply");
    console.log(JSON.stringify(reply.text));
  }
} finally {
  await runtime.close();
}
