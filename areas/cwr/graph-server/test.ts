import assert from "node:assert/strict";
import { TextLineStream } from "jsr:@std/streams@1/text-line-stream";
import {
  create,
  GraphServer,
  list,
  restore,
  type Session,
  snapshot,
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
const destination = Deno.makeTempDirSync({ dir: "/tmp", prefix: "recovery-" });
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

  const take = {
    action: snapshot,
    graphRef: id,
    requestId: "migration",
  } as const;
  const load = { ...take, action: restore } as const;
  const operator: Session = { ...alice, grants: () => [snapshot, restore] };
  const outsider: Session = { ...bob, grants: () => [snapshot, restore] };
  await assert.rejects(
    manager.invoke({ ...owner, grants: () => [restore] }, take),
    /Denied/,
  );
  await assert.rejects(manager.invoke(outsider, take), /Denied/);
  await assert.rejects(manager.invoke(operator, take), /Stop graph/);
  await assert.rejects(
    manager.invoke(operator, { ...take, requestId: "../escape" }),
    /Invalid request/,
  );
  const notes = "/files-1/docs/notes";
  Deno.mkdirSync(root + "/files-1/docs");
  Deno.writeTextFileSync(root + notes, "private notes");
  await manager.invoke(owner, { ...halt, requestId: "fence" });
  await offline();
  {
    using writer = Deno.openSync(root + "/room-1/host.lock", { append: true });
    assert(writer.tryLockSync(true));
    await assert.rejects(manager.invoke(operator, take), /still hosted/);
  }
  assert.deepEqual(await manager.invoke(operator, take), graphs);
  await assert.rejects(
    manager.invoke(operator, take),
    Deno.errors.AlreadyExists,
  );
  await assert.rejects(manager.invoke(operator, load), /empty registry/);
  await manager.close();
  await offline();
  console.log(
    "Snapshot grants, explicit stop, writer lock and overwrite refusal passed",
  );
  const folder = "/backup-" + id.slice(6) + "-migration";
  assert.equal(Deno.statSync(root + folder).mode! & 0o077, 0);
  Deno.renameSync(root + folder, destination + folder);
  manager = new GraphServer(destination, port);
  await assert.rejects(
    manager.invoke({ ...owner, grants: () => [snapshot] }, load),
    /Denied/,
  );
  await assert.rejects(manager.invoke(outsider, load), /Denied/);
  const workspaceFile = destination + folder + "/files/docs/notes";
  Deno.writeTextFileSync(workspaceFile, "changed");
  await assert.rejects(manager.invoke(operator, load), /integrity/);
  Deno.writeTextFileSync(workspaceFile, "private notes");
  const saved = destination + folder + "/room/launch.sqlite";
  const original = Deno.readFileSync(saved);
  Deno.writeFileSync(saved, original.slice(0, 100));
  await assert.rejects(manager.invoke(operator, load), /integrity/);
  Deno.writeFileSync(saved, original);
  assert.deepEqual(await manager.invoke(alice, browse), []);
  assert.throws(
    () => Deno.statSync(destination + "/room-1"),
    Deno.errors.NotFound,
  );
  const sentinel = destination + "/files-1";
  Deno.mkdirSync(sentinel);
  await assert.rejects(
    manager.invoke(operator, load),
    Deno.errors.AlreadyExists,
  );
  await assert.rejects(manager.invoke(alice, make), /Room path already exists/);
  Deno.removeSync(sentinel);
  assert.deepEqual(await manager.invoke(operator, load), graphs);
  await assert.rejects(manager.invoke(operator, load), /empty registry/);
  await manager.restore();
  await offline();
  assert.equal(Deno.readTextFileSync(destination + notes), "private notes");
  assert.deepEqual(await manager.invoke(bob, browse), []);
  assert.deepEqual(await manager.invoke(alice, browse), graphs);
  await assert.rejects(manager.invoke(stranger, resume), /Denied/);
  await manager.invoke(owner, resume); // stale receipt from the source
  await offline();
  await manager.invoke(owner, { ...resume, requestId: "cutover" });
  await login(invites[0], id, bobInvite);
  await login(invites[0], id, undefined, async (history, post) => {
    assert.deepEqual(history, ["before stop", "after restart"]);
    await post("after migration");
  });
  await manager.close();
  manager = new GraphServer(destination, port);
  await manager.restore();
  await login(invites[0], id, undefined, (history) => {
    assert.deepEqual(history, [
      "before stop",
      "after restart",
      "after migration",
    ]);
    return Promise.resolve();
  });
  console.log(
    "Clean restore, corruption rejection, workspace, access, original TLS invitation and durable reply passed",
  );
} finally {
  await manager.close();
  Deno.removeSync(destination, { recursive: true });
  Deno.removeSync(root, { recursive: true });
}
