import { printData, readData } from "../../../projects/teamworkloop/wire.ts";
import assert from "node:assert/strict";
import { TextLineStream } from "jsr:@std/streams@1/text-line-stream";
import { startHost } from "../../../projects/teamworkloop/graph_manager.ts";
import { create, list, start, stop } from "./server.ts";

const hostname = "127.0.0.1";
function port() {
  const socket = Deno.listen({ hostname, port: 0 });
  const n = socket.addr.port;
  socket.close();
  return n;
}
async function open(invite: string) {
  const { cert, token, port, route } = invite.startsWith("{")
    ? JSON.parse(invite)
    : readData(invite);
  const tcp = await Deno.connect({ hostname, port });
  if (route) {
    assert(port === endpoint);
    await tcp.write(new TextEncoder().encode("CWR1 "));
    await tcp.write(new TextEncoder().encode(route.slice(6) + "\n"));
  }
  const socket = await Deno.startTls(tcp, {
    hostname: "launch.local",
    caCerts: [cert],
  });
  const writer = socket.writable.getWriter();
  const send = (line: string) =>
    writer.write(new TextEncoder().encode(line + "\n"));
  await send("desktop-v2 " + token);
  const lines = socket.readable.pipeThrough(new TextDecoderStream())
    .pipeThrough(new TextLineStream()).getReader();
  async function read() {
    const { value } = await lines.read();
    if (!value) throw Error("Disconnected");
    return JSON.parse(value);
  }
  const greeting = await read();
  const history = [];
  for (;;) {
    const frame = await read();
    if (frame[0] === "ready") break;
    if (frame[0] === "message") history.push(frame);
    else assert(frame[0] === "conversation");
  }
  return {
    greeting,
    history,
    close() {
      socket.close();
    },
    read,
    async request(
      action: string,
      value = "",
      key = crypto.randomUUID() as string,
    ) {
      await send(JSON.stringify([key, "graph-server-v1", [action, value]]));
      const reply = await read();
      assert(reply[0] === "graph-server-v1" && reply[1] === key);
      return reply[2];
    },
    async post(text = "synthetic marker") {
      await send(JSON.stringify([crypto.randomUUID(), text, 1]));
      assert((await read())[3] === text);
    },
  };
}
const root = Deno.makeTempDirSync({ dir: "/tmp" });
const room = root + "/management", manager = root + "/private";
Deno.mkdirSync(manager, { mode: 0o700 });
const policy = (randall: string[]) =>
  Deno.writeTextFileSync(
    manager + "/grants.json",
    JSON.stringify({ randall, dan: [list, stop] }),
  );
const managementPort = port(), endpoint = port(), first = port();
const launch = () =>
  startHost(hostname, managementPort, [
    "host",
    room,
    "--bind",
    hostname,
    "--port",
    String(managementPort),
  ], {
    TEAMWORKLOOP_ROUTE_HOST: hostname,
    TEAMWORKLOOP_ROUTE_PORT: String(endpoint),
    TEAMWORKLOOP_GRAPH_SERVER_DIR: manager,
    TEAMWORKLOOP_INVITE_HOST: hostname,
    TEAMWORKLOOP_GRAPH_SERVER_PORT: String(first),
  });
const login = (name: string) =>
  open(
    Deno.readTextFileSync(
      name === "randall"
        ? manager + "/Management.workloopgraph"
        : room + "/" + name + ".invite",
    ),
  );
let host;
try {
  policy([create, list, start, stop]);
  host = await launch();
  const alice = await login("randall"), bob = await login("dan");
  assert(alice.greeting[9].includes("graph-server-v1"));
  assert(await bob.request(create, "Playground", "same") === null);
  const result = await alice.request(create, "Playground", "same");
  assert(result?.invitation);
  const id = result.rows[0].id;
  assert((await bob.request(list)).rows.length === 0);
  assert(await bob.request(stop, id) === null);
  const child = await open(result.invitation);
  assert(
    child.greeting[12] === id && !child.greeting[9].includes("graph-server-v1"),
  );
  const second = await alice.request(create, "Playground", "second");
  const beta = await open(second.invitation);
  type Ticket = { route: string; cert: string; token: string };
  const a = readData<Ticket>(result.invitation),
    b = readData<Ticket>(second.invitation);
  assert(a.route === id && b.route === beta.greeting[12] && b.route !== id);
  assert(a.cert !== b.cert && a.token !== b.token);
  await assert.rejects(open(printData({ ...a, route: b.route })));
  await assert.rejects(open(printData({ ...b, token: a.token })));
  await assert.rejects(
    open(
      printData({
        ...a,
        route: "cwp://00000000-0000-7000-8000-000000000000",
      }),
    ),
  );
  await child.post();
  child.close();
  assert((await alice.request(stop, id)).rows[0].id === id);
  await assert.rejects(open(result.invitation));
  await beta.post("second only");
  beta.close();
  policy([list]);
  assert(await alice.request(create, "Playground", "same") === null);
  assert(await alice.request(start, id) === null);
  await alice.post();
  assert((await bob.read())[3] === "synthetic marker");
  alice.close();
  bob.close();
  await host.stop();
  host = await launch();
  const again = await login("randall");
  assert(
    again.history.length === 1 && again.history[0][3] === "synthetic marker",
  );
  await assert.rejects(open(result.invitation));
  const restored = await open(second.invitation);
  assert(
    restored.history.length === 1 && restored.history[0][3] === "second only",
  );
  restored.close();
  policy([create, list, start, stop]);
  assert(
    (await again.request(create, "Playground", "same")).invitation ===
      result.invitation,
  );
  assert((await again.request(start, id)).rows[0].id === id);
  const reopened = await open(result.invitation);
  assert(
    reopened.greeting[12] === id && reopened.history.length === 1 &&
      reopened.history[0][3] === "synthetic marker",
  );
  reopened.close();
  again.close();
  console.log(
    "Private delivery, grants, ownership, restart and history passed",
  );
} finally {
  await host?.stop();
  Deno.removeSync(root, { recursive: true });
}
