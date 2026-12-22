import { readEvent, request } from "./graph_protocol.ts";
import { TextLineStream } from "jsr:@std/streams@1/text-line-stream";
import { strict as assert } from "node:assert";

const root = await Deno.makeTempDir();
const folder = root + "/room";
const base = "cwp://com.example/graphs/g7";
const host = new Deno.Command(Deno.execPath(), {
  args: [
    "run",
    "-A",
    import.meta.dirname + "/io.ts",
    "chat",
    "host",
    folder,
    "--port",
    "0",
  ],
  env: { TEAMWORKLOOP_GRAPH_BASE: base },
  stdout: "piped",
}).spawn();
const reader = (stream: ReadableStream<Uint8Array>) =>
  stream.pipeThrough(new TextDecoderStream()).pipeThrough(new TextLineStream())
    .getReader();
const deadline = setTimeout(() => host.kill(), 15000);
try {
  const port = Number(
    (await reader(host.stdout).read()).value?.split(" ").at(-1),
  );
  assert(port > 0);
  const join = async (name: string, legacy = false) => {
    const { token, cert } = JSON.parse(
      await Deno.readTextFile(folder + "/" + name + ".invite"),
    );
    const socket = await Deno.startTls(
      await Deno.connect({ hostname: "127.0.0.1", port }),
      { hostname: "launch.local", caCerts: [cert] },
    );
    const writer = socket.writable.getWriter();
    const send = (line: string) =>
      writer.write(new TextEncoder().encode(line + "\n"));
    const frames = reader(socket.readable);
    const next = async () =>
      (legacy ? JSON.parse : readEvent)((await frames.read()).value!);
    await send((legacy ? "desktop-v2 " : "cwr-rbel-v1 ") + token);
    const greeting = await next();
    if (legacy) assert.equal(greeting.pop(), base);
    assert.equal(greeting.at(-1), "typing-v1");
    for (;;) {
      const [kind] = await next();
      if (kind === "ready") break;
      assert.equal(kind, "conversation");
    }
    return { send, next };
  };
  const viewer = await join("randall");
  const older = await join("randall", true);
  const sender = await join("dan");
  await viewer.send("(subscribe-typing)");
  // The branch receipt confirms that the host processed the subscription.
  await viewer.send(
    request("branch", "create-branch", { title: "Example", parent: 1 }),
  );
  const [, [id]] = await viewer.next();
  assert(id > 1);
  for (const peer of [older, sender]) {
    assert.equal((await peer.next())[1][0], id);
  }
  await sender.send("(subscribe-typing)");
  await sender.send("(typing (conversation 99999) (active t))");
  for (const active of [true, false]) {
    await sender.send(
      "(typing (conversation " + id + ") (active " + (active ? "t" : "false") +
        "))",
    );
    assert.deepEqual(await viewer.next(), ["typing", id, "dan", active]);
  }
  await join("randall");
  // The next real message must be the first event for the legacy peer and sender.
  await sender.send(
    request("receipt", "send-message", { conversation: 1, text: "hello" }),
  );
  for (const peer of [older, sender, viewer]) {
    assert.equal((await peer.next())[0], "message");
  }
  console.log("Passed typing delivery, subscription isolation and replay");
} finally {
  clearTimeout(deadline);
  try {
    host.kill();
  } catch { /* already stopped */ }
  await host.status;
  await Deno.remove(root, { recursive: true });
}
