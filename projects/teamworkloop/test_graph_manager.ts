import assert from "node:assert/strict";
import { join } from "node:path";
import { TextLineStream } from "jsr:@std/streams@1/text-line-stream";
import { connectRoom } from "./remote.ts";
import { parseSetup } from "./customer_setup.ts";
const [viewer = import.meta.dirname + "/test_graph_viewer.ts", home] =
  Deno.args;
if (!viewer?.startsWith("/")) {
  throw Error(
    "Supply viewer module and optionally the approved home for live turns",
  );
}
const root = Deno.realPathSync(
  Deno.makeTempDirSync({ dir: "/tmp", prefix: "gs-" }),
);
const app = import.meta.dirname!;
const bind = "127.0.0.1";
const dir = join(root, "manager");
const env = {
  TEAMWORKLOOP_CODEX_HOME: home || root,
  TEAMWORKLOOP_PRESTART_WORKER: "0",
};
const children = new Set<Deno.ChildProcess>();
const clients: Awaited<ReturnType<typeof connectRoom>>[] = [];
const command = "@assistant set up customer Fieldstone Trial";
const ports = () => {
  for (let i = 0; i < 64; i++) {
    const port = 20000 + Math.floor(Math.random() * 30000);
    const listeners: Deno.Listener[] = [];
    try {
      for (let n = 0; n < 6; n++) {
        listeners.push(Deno.listen({ hostname: bind, port: port + n }));
      }
      return port;
    } catch (e) {
      if (!(e instanceof Deno.errors.AddrInUse)) throw e;
    } finally {
      for (const l of listeners) l.close();
    }
  }
  throw Error("No test ports");
};
const port = ports();
async function start(args: string[], extra: Record<string, string> = {}) {
  const child = new Deno.Command(Deno.execPath(), {
    args: ["run", "-A", ...args],
    env: { ...env, ...extra },
    stdout: "piped",
    stderr: "inherit",
  }).spawn();
  children.add(child);
  const reader = child.stdout.pipeThrough(new TextDecoderStream()).pipeThrough(
    new TextLineStream(),
  ).getReader();
  const line = (await reader.read()).value;
  assert(line, "failed startup " + args[0]);
  void (async () => {
    while (!(await reader.read()).done) { /*drain*/ }
  })().catch(() => {});
  return { child, line };
}
async function stop(child: Deno.ChildProcess) {
  try {
    child.kill();
  } catch { /*closed*/ }
  await child.status;
  children.delete(child);
}
async function joinRoom(path: string, n: number, person = "dan") {
  const c = await connectRoom(join(path, person + ".invite"), bind, n);
  clients.push(c);
  return c.conversations[0];
}
const startManager = () =>
  start([
    app + "/graph_manager.ts",
    dir,
    viewer,
    String(port),
    bind,
    "localhost",
  ], { PATH: root + ":" + Deno.env.get("PATH") });
async function page(url: string, expected: string) {
  const response = await fetch(url);
  assert.equal(response.status, 200);
  const content = await response.text();
  assert(content.includes(expected), expected + " missing from " + url);
}
const timer = setTimeout(() => {
  for (const c of children) c.kill();
  throw Error("rehearsal timeout");
}, 300000);
try {
  if (!home) {
    Deno.writeTextFileSync(root + "/codex", "#!/bin/sh\nexit 1\n", {
      mode: 0o700,
    });
  }
  assert.equal(parseSetup("@assistant set up customer ../oops | hi"), null);
  const manager = await startManager();
  assert.equal(manager.line, "Ready " + dir + "/setup.sock");
  async function privateCall(request: string) {
    using connection = await Deno.connect({
      transport: "unix",
      path: dir + "/setup.sock",
    });
    await connection.writable.getWriter().write(
      new TextEncoder().encode(request + "\n"),
    );
    const lines = connection.readable.pipeThrough(new TextDecoderStream())
      .pipeThrough(new TextLineStream());
    return (await lines.getReader().read()).value;
  }
  assert.equal(
    await privateCall('(setup "Unexpected" "extra")'),
    '(("error" "invalid"))',
  );
  assert.equal(await privateCall("(list)"), '(("customers" ()))');
  const delivery = join(root, "delivery");
  const host = await start([
    app + "/io.ts",
    "chat",
    "host",
    delivery,
    "--assistant",
    "--port",
    "0",
  ], {
    TEAMWORKLOOP_SETUP_SOCKET: dir + "/setup.sock",
    TEAMWORKLOOP_SETUP_OPERATORS: "randall",
    PATH: root + ":" + Deno.env.get("PATH"),
  });
  const address = Number(host.line.split(" ").at(-1));
  const operator = await joinRoom(delivery, address, "randall");
  const reviewer = await joinRoom(delivery, address);
  const ask = async (chat: typeof operator, text: string) => {
    const q = await chat.sendMessage(text);
    const reply = await q.completion;
    assert.equal(reply.replyToMessageRef?.[2], q.messageRef[2]);
    return reply.text;
  };
  assert.match(await ask(reviewer, command), /Only configured/);
  assert.match(
    await ask(operator, "@assistant set up customer ../invalid"),
    /Use @assistant/,
  );
  // Exercise the JSON client boundary separately from the chat command.
  const customers = async (name: string, ...action: string[]) => {
    const { cert, token } = JSON.parse(
      Deno.readTextFileSync(join(delivery, name + ".invite")),
    );
    using tls = await Deno.startTls(
      await Deno.connect({ hostname: bind, port: address }),
      { hostname: "launch.local", caCerts: [cert] },
    );
    const writer = tls.writable.getWriter();
    const send = (line: string) =>
      writer.write(new TextEncoder().encode(line + "\n"));
    const lines = tls.readable.pipeThrough(new TextDecoderStream()).pipeThrough(
      new TextLineStream(),
    ).getReader();
    const next = async () => JSON.parse((await lines.read()).value!);
    await send("desktop-v2 " + token);
    const greeting = await next();
    assert.equal(greeting[9].includes("customers-v1"), name === "randall");
    while ((await next())[0] !== "ready") { /* drain history */ }
    await send(JSON.stringify(["test", "customers-v1", action]));
    const [kind, receipt, result] = await next();
    assert.equal(kind, "customers-v1");
    assert.equal(receipt, "test");
    return result;
  };
  const inventory = async () => (await customers("randall", "list")).customers;
  assert.equal(await customers("dan", "setup", "Denied"), null);
  assert.equal(
    (await customers("randall", "setup", "../oops")).error,
    "invalid",
  );
  assert.deepEqual(await inventory(), []);
  const messages = await reviewer.readMessages();
  const block = Deno.listen({ hostname: bind, port: port + 3 });
  try {
    const { message: partial } = await customers(
      "randall",
      "setup",
      "Fieldstone Trial",
    );
    assert.match(partial, /incomplete at B/);
    assert.match(partial, /Operations/);
    assert.match(partial, /Delivery/);
  } finally {
    block.close();
  }
  const saved = () =>
    JSON.parse(Deno.readTextFileSync(dir + "/customers.json"));
  const [{ id }] = saved();
  const graph = (key: string) => join(dir, id + "-" + key);
  const note = graph("c") + "/files/note.md";
  Deno.writeTextFileSync(note, "Keep this work");
  assert.equal(await customers("dan", "list"), null);
  assert.equal(await customers("dan", "retry", id), null);
  assert.equal(
    (await customers("randall", "retry", "unknown")).error,
    "invalid",
  );
  const [partial] = await inventory();
  assert.equal(partial.graphs[1].state, "port_busy");
  assert.deepEqual(Object.keys(partial).sort(), ["business", "graphs", "id"]);
  assert.deepEqual(Object.keys(partial.graphs[0]).sort(), [
    "files",
    "hasBrief",
    "id",
    "key",
    "port",
    "role",
    "state",
  ]);
  // B now has a free port, but its first certificate request fails.
  const openssl = join(root, "openssl");
  Deno.writeTextFileSync(openssl, "#!/bin/sh\nexit 1\n", { mode: 0o700 });
  try {
    const failed = await customers("randall", "retry", id);
    assert.match(failed.message, /incomplete at B/);
    assert.equal((await inventory())[0].graphs[1].state, "failed");
  } finally {
    Deno.removeSync(openssl);
  }
  const { message: result }: { message: string } = await customers(
    "randall",
    "retry",
    id,
  );
  const [ready] = await inventory();
  for (const [i, graph] of ready.graphs.entries()) {
    assert.equal(graph.id, partial.graphs[i].id);
    assert.equal(graph.state, "running");
    assert.equal(graph.hasBrief, false);
  }
  assert.deepEqual(await reviewer.readMessages(), messages);
  console.log(
    "PASS private setup, inventory, denied operations and retry by ID",
  );
  console.log(result);
  assert.match(result, /three graphs running/);
  assert.equal(await ask(operator, command), result);
  assert.equal(await ask(operator, command.toLowerCase()), result);
  assert.equal("job" in saved()[0], false);
  for (const key of ["a", "b", "c"]) {
    const files = graph(key) + "/files/";
    assert.throws(
      () => Deno.statSync(files + "brief.md"),
      Deno.errors.NotFound,
    );
    assert.doesNotMatch(
      Deno.readTextFileSync(files + "INTENT.md"),
      /brief\.md/,
    );
  }
  Deno.writeTextFileSync(
    graph("b") + "/files/brief.md",
    "Draft a library pickup reminder in draft.md. Books are held for six days. Do not send.",
  );
  assert.equal(await ask(operator, command), result);
  assert.equal(saved().length, 1);
  assert.equal((await inventory())[0].graphs[1].hasBrief, true);
  assert.equal(Deno.readTextFileSync(note), "Keep this work");
  assert((await reviewer.readMessages()).some((m) => m.text === result));
  const urls = Array.from(result.matchAll(/\]\((http:[^)]+)\)/g), (m) => m[1]);
  assert.equal(urls.length, 6);
  for (const [i, key] of ["c", "b", "a"].entries()) {
    const base = Deno.readTextFileSync(graph(key) + "/room/graph-base").trim();
    assert(result.includes(base));
    assert.equal(
      urls[i * 2],
      "http://localhost:" + (port + 2 * i + 1) + "/INTENT.md",
    );
    await page(urls[i * 2], base);
    await page(urls[i * 2 + 1], "INTENT.md");
    const ticket = graph(key) + "/room/dan.invite";
    const { host: address, port: roomPort } = JSON.parse(
      Deno.readTextFileSync(ticket),
    );
    assert.equal(address, "localhost");
    assert.equal(roomPort, port + 2 * i);
    const chat = await joinRoom(graph(key) + "/room", port + 2 * i);
    if (home) {
      const text = await ask(
        chat,
        key === "b"
          ? "@assistant What did we agree to deliver? Please draft it and link the result for review."
          : "@assistant What is your role here and which business are you helping? Answer in one sentence.",
      );
      console.log(key, text.slice(0, 500));
      if (key === "b") {
        assert.match(text, /six days|6 days/i);
        const url = urls[3] + "draft.md";
        assert(text.includes(url), "no shareable draft URL");
        const html = await (await fetch(url)).text();
        assert.match(html, /six days|6 days/i);
      } else {
        assert.match(text, /Fieldstone/i);
        assert.match(text, key === "a" ? /deliv/i : /operat/i);
      }
    }
  }
  await page(urls[3] + "brief.md", "six days");
  console.log(
    "PASS delivery command, operator check, partial retry, duplicate, later brief, links, joins",
  );
  const before = Deno.readTextFileSync(graph("b") + "/room/randall.invite");
  const beforeRestart = await inventory();
  await stop(manager.child);
  assert.deepEqual(await customers("randall", "list"), {
    error: "unavailable",
  });
  await startManager();
  assert.deepEqual(await inventory(), beforeRestart);
  assert.equal(await ask(operator, command), result);
  await page(urls[1] + "note.md", "Keep this work");
  await page(urls[3] + "brief.md", "six days");
  if (before !== Deno.readTextFileSync(graph("b") + "/room/randall.invite")) {
    throw Error("Invitation changed");
  }
  const peer = await joinRoom(graph("b") + "/room", port + 2, "randall");
  if (home) {
    assert(
      (await peer.readMessages()).some((m) =>
        m.text.includes(urls[3] + "draft.md")
      ),
    );
  }
  console.log("PASS restart with same graph IDs, links, invitation and files");
} finally {
  clearTimeout(timer);
  for (const c of clients) await c.close().catch(() => {});
  for (const c of children) await stop(c);
  Deno.removeSync(root, { recursive: true });
}
