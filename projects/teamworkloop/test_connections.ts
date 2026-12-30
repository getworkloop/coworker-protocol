import { TextLineStream } from "jsr:@std/streams@1/text-line-stream";
import { strict as assert } from "node:assert";

const root = await Deno.makeTempDir();
const folder = root + "/room";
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
  stdout: "piped",
  stderr: "piped",
}).spawn();
const reader = (stream: ReadableStream<Uint8Array>) =>
  stream.pipeThrough(new TextDecoderStream()).pipeThrough(new TextLineStream())
    .getReader();
const output = reader(host.stdout);
const logs = reader(host.stderr);
async function expect(
  event: string,
  stage?: string,
  id?: number,
  expectedLine?: string,
) {
  const line = (await logs.read()).value;
  assert(line, "missing " + event);
  const { connection, time, historyMs, firstLine, invitationMs, ...fields } =
    JSON.parse(line);
  assert.equal(firstLine, expectedLine);
  if (expectedLine) {
    assert(Number.isInteger(invitationMs) && invitationMs >= 0);
  } else assert.equal(invitationMs, undefined);
  assert(Number.isSafeInteger(connection));
  if (id !== undefined) assert.equal(connection, id);
  assert.equal(new Date(time).toISOString(), time);
  if (event === "ready") {
    assert(Number.isInteger(historyMs) && historyMs >= 0);
    if (fields.replayMode) {
      assert.equal(fields.replayMode, "full");
      assert.equal(fields.catalogMs + fields.replayMs, historyMs);
      assert(fields.roomsCount >= 1);
      for (
        const k of [
          "replayMode",
          "catalogMs",
          "replayMs",
          "queueMs",
          "authMs",
          "messagesReplayed",
          "roomsCount",
          "hostBuildSha",
        ]
      ) delete fields[k];
    }
  } else assert.equal(historyMs, undefined);
  assert.deepEqual(fields, stage ? { event, stage } : { event });
  return connection;
}
const deadline = setTimeout(() => host.kill(), 45000);
try {
  const port = Number((await output.read()).value?.split(" ").at(-1));
  assert(port > 0);
  const { token, cert } = JSON.parse(
    await Deno.readTextFile(folder + "/randall.invite"),
  );
  const dial = () => Deno.connect({ hostname: "127.0.0.1", port });
  const send = (s: Deno.Conn, text: string) =>
    s.write(new TextEncoder().encode(text + "\n"));
  const tls = (socket: Deno.TcpConn) =>
    Deno.startTls(socket, {
      hostname: "launch.local",
      caCerts: [cert],
    });
  const bad = await dial();
  await send(bad, "not TLS");
  bad.close();
  await expect("tls_failed");
  const stalled = await dial();
  const stalledId = await expect("tls_timeout");
  const delayed = await tls(stalled);
  await send(delayed, "desktop-v2 " + token);
  await expect("authenticated", undefined, stalledId);
  await expect("ready", undefined, stalledId);
  delayed.close();
  await expect("disconnected", "ready", stalledId);
  const idle = await tls(await dial());
  await idle.handshake();
  const idleId = await expect("invitation_timeout");
  await expect("disconnected", "invitation", idleId, "none");
  idle.close();
  const early = await tls(await dial());
  await early.handshake();
  early.close();
  await expect("disconnected", "invitation", undefined, "none");
  const partial = await tls(await dial());
  await partial.write(new TextEncoder().encode("desktop-v2 private-fragment"));
  await partial.closeWrite();
  await expect("disconnected", "invitation", undefined, "partial");
  partial.close();
  const rejected = await tls(await dial());
  await send(rejected, "desktop-v2 private-invalid-token");
  const rejectedId = await expect("rejected");
  await expect("disconnected", "rejected", rejectedId);
  rejected.close();
  const client = await tls(await dial());
  await send(client, "desktop-v2 " + token);
  const id = await expect("authenticated");
  assert.notEqual(id, rejectedId);
  await expect("ready", undefined, id);
  const frames = reader(client.readable);
  while (true) {
    const frame = (await frames.read()).value;
    assert(frame);
    if (JSON.parse(frame)[0] === "ready") break;
  }
  await send(client, "desktop-interactive-v1 secret bad private 12");
  await send(client, "desktop-interactive-v1 2026.12.29 - canary 321");
  const metrics = JSON.parse((await logs.read()).value!);
  assert.equal(metrics.event, "desktop_interactive");
  assert.equal(metrics.desktopVersion, "2026.12.29");
  assert.equal(metrics.interactiveMs, 321);
  await send(client, "desktop-interactive-v1 1.2.3 - beta 322");
  client.close();
  await expect("disconnected", "ready", id);
  console.log("Connection diagnostics passed");
} finally {
  clearTimeout(deadline);
  try {
    host.kill();
  } catch { /* host exited */ }
  await host.status;
  await Deno.remove(root, { recursive: true });
}
