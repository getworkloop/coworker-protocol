import assert from "node:assert/strict";
import { TextLineStream } from "jsr:@std/streams@1/text-line-stream";
import {
  create,
  GraphServer,
  list,
  type Session,
  start,
  stop,
} from "./server.ts";

async function login(
  bytes: Uint8Array,
  expected: string,
  other?: Uint8Array,
  check?: (
    history: string[],
    post: (text: string) => Promise<void>,
  ) => Promise<void>,
) {
  const decode = (b: Uint8Array) => JSON.parse(new TextDecoder().decode(b));
  const { host, port, cert } = decode(bytes);
  assert.equal(host, "127.0.0.1");
  const conn = await Deno.startTls(
    await Deno.connect({ hostname: host, port }),
    { hostname: "launch.local", caCerts: [cert] },
  );
  try {
    await conn.write(
      new TextEncoder().encode(
        "desktop-v2 " + decode(other ?? bytes).token + "\n",
      ),
    );
    const lines = conn.readable.pipeThrough(new TextDecoderStream())
      .pipeThrough(new TextLineStream()).getReader();
    if (other) {
      try {
        assert((await lines.read()).done, "cross-room token accepted");
      } catch (e) {
        if (!(e instanceof Deno.errors.UnexpectedEof)) throw e;
      }
      return;
    }
    const welcome = JSON.parse((await lines.read()).value!);
    assert.equal(welcome[0], "desktop-v2");
    assert.equal(welcome[1], "randall");
    assert.equal(welcome[12], expected);
    const history: string[] = [];
    while (true) {
      const frame = JSON.parse((await lines.read()).value!);
      if (frame[0] === "ready") break;
      if (frame[0] === "message") history.push(frame[3]);
    }
    await check?.(history, async (text) => {
      const receipt = crypto.randomUUID();
      await conn.write(
        new TextEncoder().encode(JSON.stringify([receipt, text, 1]) + "\n"),
      );
      const frame = JSON.parse((await lines.read()).value!);
      assert.equal(frame[0], "message");
      assert.equal(frame[3], text);
      assert.equal(frame[5], receipt);
    });
  } finally {
    try {
      conn.close();
    } catch { /* rejected */ }
  }
}

const root = Deno.makeTempDirSync({ dir: "/tmp", prefix: "playground-" });
const probe = Deno.listen({ hostname: "127.0.0.1", port: 0 });
const port = probe.addr.port;
probe.close();
const invites: Uint8Array[] = [];
const alice: Session = {
  principal: "alice",
  grants: () => [create, list],
  deliver: (bytes) => {
    invites.push(bytes);
  },
};
const bob: Session = {
  principal: "bob",
  grants: () => [list],
  deliver: () => {
    throw Error("unexpected delivery");
  },
};
const make = {
  action: create,
  requestId: "first",
  name: "Playground",
} as const;
const browse = { action: list, requestId: "catalog" } as const;
let manager = new GraphServer(root, port);
try {
  assert.throws(() => new GraphServer(root, port), /already running/);
  await assert.rejects(manager.invoke(bob, make), /Denied/);
  await assert.rejects(
    manager.invoke({ ...alice, grants: () => [create] }, browse),
    /Denied/,
  );
  await assert.rejects(
    manager.invoke(alice, { ...make, name: "Different" }),
    /Denied/,
  );
  assert(!Array.from(Deno.readDirSync(root)).some((x) => x.isDirectory));
  console.log("Unauthorized and invalid calls created no room");
  await assert.rejects(
    manager.invoke({
      ...alice,
      deliver: () => {
        throw Error("lost reply");
      },
    }, make),
    /lost reply/,
  );
  const graphs = await manager.invoke(alice, browse);
  assert.equal(graphs.length, 1);
  const id = graphs[0].id;
  assert.match(id, /^cwp:\/\/[0-9a-f-]{36}$/);
  assert.deepEqual(graphs, [{ name: "Playground", id }]);
  assert.deepEqual(await manager.invoke(alice, make), graphs);
  await login(invites[0], id);
  assert.deepEqual(await manager.invoke(bob, browse), []);
  console.log("Retry after delivery failure and Desktop v2 login passed");
  let bobInvite: Uint8Array | undefined;
  const other = await manager.invoke({
    ...bob,
    grants: () => [create],
    deliver: (bytes) => {
      bobInvite = bytes;
    },
  }, make);
  assert(bobInvite);
  await login(bobInvite, other[0].id);
  assert.notEqual(other[0].id, id);
  assert.deepEqual(await manager.invoke(bob, browse), other);
  await login(invites[0], id, bobInvite!);
  console.log(
    "Same request ID, separate owners and cross-room rejection passed",
  );
  const halt = { action: stop, graphRef: id, requestId: "pause" } as const;
  const resume = { action: start, graphRef: id, requestId: "resume" } as const;
  const owner: Session = { ...alice, grants: () => [start, stop] };
  const stranger: Session = { ...bob, grants: () => [start, stop] };
  for (const command of [halt, resume]) {
    const wrongGrant: Session = {
      ...alice,
      grants: () => [create, list, command.action === stop ? start : stop],
    };
    await assert.rejects(manager.invoke(wrongGrant, command), /Denied/);
    await assert.rejects(manager.invoke(stranger, command), /Denied/);
  }
  const offline = () =>
    assert.rejects(async () => {
      const socket = await Deno.connect({ hostname: "127.0.0.1", port });
      socket.close();
    }, Deno.errors.ConnectionRefused);
  await login(
    invites[0],
    id,
    undefined,
    async (_, post) => await post("before stop"),
  );
  await login(bobInvite, other[0].id, undefined, async (_, post) => {
    assert.deepEqual(await manager.invoke(owner, halt), graphs);
    await offline();
    await post("neighbor still online");
  });
  console.log("Lifecycle grants, owner checks and live neighbor passed");
  await manager.close();
  manager = new GraphServer(root, port);
  await manager.restore();
  await offline();
  await login(bobInvite, other[0].id, undefined, (history) => {
    assert.deepEqual(history, ["neighbor still online"]);
    return Promise.resolve();
  });
  assert.deepEqual(await manager.invoke(alice, browse), graphs);
  assert.deepEqual(await manager.invoke(alice, make), graphs);
  await offline();
  assert.deepEqual(await manager.invoke(owner, resume), graphs);
  await manager.invoke(owner, halt); // delayed retry of the pre-restart stop
  await login(invites[0], id, undefined, async (history, post) => {
    assert.deepEqual(history, ["before stop"]);
    await post("after restart");
  });
  console.log(
    "Stopped state, delayed retry, original identity and history passed",
  );
  assert.equal(invites.length, 2);
  assert(
    invites[0].every((byte, i) => byte === invites[1][i]) &&
      invites[0].length === invites[1].length,
    "invitation changed",
  );
  await assert.rejects(manager.invoke(bob, make), /Denied/);
  console.log(
    "Restart preserved IDs, visibility, original invitation and retry grants",
  );
} finally {
  await manager.close();
  Deno.removeSync(root, { recursive: true });
}
