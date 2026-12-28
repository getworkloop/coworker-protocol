import { strict as assert } from "node:assert";
import { dialRoom, roomHost } from "./room_host.ts";
import { connectRoom } from "./remote.ts";
import { startTestRoom } from "./test_room.ts";

const example = "cwp://com.teamworkloop.mesh.studio/";
assert.equal(roomHost(example), "studio.mesh.teamworkloop.com");
assert.equal(
  roomHost("cwp://com.teamworkloop.mesh.customer.studio-2"),
  "studio-2.customer.mesh.teamworkloop.com",
);
for (const host of ["127.0.0.1", "::1", "studio.mesh.teamworkloop.com"]) {
  assert.equal(roomHost(host), host);
}
for (
  const suffix of [
    "",
    "-bad",
    "a".repeat(64),
    "a.b",
    "a:8142",
    "a@b",
    "a/path",
    "a?x",
    "a#y",
  ]
) {
  assert.throws(
    () => roomHost("cwp://com.teamworkloop.mesh." + suffix),
    /Expected a Mesh room root/,
  );
}
await assert.rejects(
  dialRoom(example, () => Promise.reject(Error("ENOTFOUND"))),
  /studio\.mesh\.teamworkloop\.com.*ENOTFOUND\s+Check Mesh DNS/,
);

// Redirect only the expected Mesh hostname. TLS and room admission are real.
const root = await Deno.makeTempDir();
try {
  const events: string[] = [];
  const room = await startTestRoom(root, false, (line) => events.push(line));
  const connect = Deno.connect;
  try {
    let calls = 0;
    Deno.connect = new Proxy(connect, {
      apply(target, receiver, [options]) {
        assert.equal(options.hostname, "studio.mesh.teamworkloop.com");
        calls++;
        return Reflect.apply(target, receiver, [{
          ...options,
          hostname: "127.0.0.1",
        }]);
      },
    });
    const invite = root + "/room/dan.invite";
    const marker = crypto.randomUUID();
    const channel = await room.a.createChannel!("#mesh", "mesh");
    await channel.sendMessage(marker);
    const client = await connectRoom(invite, example, room.port);
    try {
      assert.deepEqual(client.conversations.map((c) => c.title), [
        "#general",
        "#mesh",
      ]);
      assert(
        (await client.conversations[1].readMessages()).some((m) =>
          m.text === marker
        ),
      );
    } finally {
      await client.close();
    }
    const ticket = JSON.parse(await Deno.readTextFile(invite));
    await Deno.writeTextFile(
      root + "/invalid",
      JSON.stringify({ ...ticket, token: crypto.randomUUID() }),
    );
    await assert.rejects(
      connectRoom(root + "/invalid", example, room.port),
    );
    assert.equal(calls, 2);
  } finally {
    Deno.connect = connect;
    await room.close();
  }
  assert(events.some((line) => line.includes('"event":"rejected"')));
} finally {
  await Deno.remove(root, { recursive: true });
}
