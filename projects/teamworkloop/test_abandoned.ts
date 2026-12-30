import { strict as assert } from "node:assert";
import { TextLineStream } from "jsr:@std/streams@1/text-line-stream";

// Hold the second catalog while TLS keeps accepting data. Instrument a
// temporary sibling so imports, RBel documents and the store stay real.
const dir = import.meta.dirname!;
const source = await Deno.readTextFile(dir + "/io.ts");
const hook = "storeTimer = watchStore(c, p.pid);";
assert(source.includes(hook));
const root = await Deno.makeTempDir();
const script = await Deno.makeTempFile({ dir, suffix: ".ts" });
await Deno.writeTextFile(
  script,
  "let catalogs = 0;\n" + source.replace(
    hook,
    `
  if (c === "reaction-history") console.error(JSON.stringify({event:"reactions"}));
  if (c === "desktop-catalog") {
    console.error(JSON.stringify({event:"catalog", count:++catalogs}));
    if (catalogs === 2) await Deno.stdin.read(new Uint8Array(1));
  }
  ` + hook,
  ),
);
const host = new Deno.Command(Deno.execPath(), {
  args: ["run", "-A", script, "chat", "host", root + "/room", "--port", "0"],
  stdin: "piped",
  stdout: "piped",
  stderr: "piped",
}).spawn();
const lines = (s: ReadableStream<Uint8Array>) =>
  s.pipeThrough(new TextDecoderStream()).pipeThrough(new TextLineStream())
    .getReader();
const logs = lines(host.stderr);
let catalogs = 0;
async function until(event: string) {
  while (true) {
    const { value } = await logs.read();
    assert(value, "host exited waiting for " + event);
    const row = JSON.parse(value);
    assert.notEqual(
      row.event,
      "reactions",
      "queried reactions for a closed socket",
    );
    if (row.event === "catalog") catalogs = row.count;
    if (row.event === event) return row;
  }
}
const timeout = setTimeout(() => host.kill(), 120000);
try {
  const port = Number(
    (await lines(host.stdout).read()).value?.split(" ").at(-1),
  );
  if (!(port > 0)) {
    throw Error((await logs.read()).value ?? "Host failed to start");
  }
  const { cert, token } = JSON.parse(
    await Deno.readTextFile(root + "/room/randall.invite"),
  );
  const login = async () => {
    const socket = await Deno.startTls(
      await Deno.connect({ hostname: "127.0.0.1", port }),
      { hostname: "launch.local", caCerts: [cert] },
    );
    await send(socket, "desktop-v2 " + token);
    return socket;
  };
  const send = async (socket: Deno.TlsConn, line: string) => {
    let bytes = new TextEncoder().encode(line + "\n");
    while (bytes.length) bytes = bytes.subarray(await socket.write(bytes));
  };
  const ready = async (socket: Deno.TlsConn) => {
    const reader = lines(socket.readable);
    const messages = [];
    while (true) {
      const { value } = await reader.read();
      assert(value, "closed before ready");
      const frame = JSON.parse(value);
      if (frame[0] === "message") messages.push(frame[3]);
      if (frame[0] === "ready") return messages;
    }
  };
  const writer = await login();
  await ready(writer);
  await until("ready");
  const blocker = await login();
  assert.equal((await until("catalog")).count, 2);
  const abandoned = 13;
  for (let i = 0; i < abandoned; i++) {
    const dropped = await login();
    await dropped.closeWrite();
    assert.equal((await until("disconnected")).firstLine, "queued");
    dropped.close();
  }
  await send(writer, "subscribe-reactions");
  for (const id of ["first", "second"]) {
    await send(writer, JSON.stringify([id, "queued " + id, 1]));
  }
  await writer.closeWrite();
  assert.equal((await until("disconnected")).stage, "ready");
  const retry = await login();
  const released = performance.now();
  await host.stdin.getWriter().write(new Uint8Array([1]));
  await ready(blocker);
  const messages = await ready(retry);
  await until("ready");
  await until("ready");

  assert.deepEqual(messages, ["queued first", "queued second"]);
  console.log({
    releaseToReadyMs: Math.round(performance.now() - released),
    abandoned,
    catalogs,
    extraCatalogs: catalogs - 3,
    writes: messages,
  });
  assert.equal(catalogs, 3);
  retry.close();
  blocker.close();
} finally {
  clearTimeout(timeout);
  try {
    host.kill();
  } catch { /* exited */ }
  await host.status;
  await Deno.remove(script);
  await Deno.remove(root, { recursive: true });
}
