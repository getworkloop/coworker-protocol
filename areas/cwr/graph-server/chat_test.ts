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
  const { cert, token, port } = JSON.parse(invite);
  const socket = await Deno.startTls(await Deno.connect({ hostname, port }), {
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
    async post() {
      await send(JSON.stringify(["marker", "synthetic marker", 1]));
      assert((await read())[3] === "synthetic marker");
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
const managementPort = port(), first = port();
const launch = () =>
  startHost(hostname, managementPort, [
    "host",
    room,
    "--bind",
    hostname,
    "--port",
    String(managementPort),
  ], {
    TEAMWORKLOOP_GRAPH_SERVER_DIR: manager,
    TEAMWORKLOOP_INVITE_HOST: hostname,
    TEAMWORKLOOP_GRAPH_SERVER_PORT: String(first),
  });
const login = (name: string) =>
  open(Deno.readTextFileSync(room + "/" + name + ".invite"));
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
  await child.post();
  child.close();
  assert((await alice.request(stop, id)).rows[0].id === id);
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
  policy([create, list, start, stop]);
  assert(
    (await again.request(create, "Playground", "same")).invitation ===
      result.invitation,
  );
  assert((await again.request(start, id)).rows[0].id === id);
  const reopened = await open(result.invitation);
  assert(
    reopened.greeting[12] === id &&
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
