import assert from "node:assert/strict";
import { acceptRoute, listenRoutes } from "./route.ts";

Deno.test("unknown and malformed prefixes close without sending anything to a backend", async () => {
  const hostname = "127.0.0.1";
  const probe = Deno.listen({ hostname, port: 0 });
  const port = probe.addr.port;
  probe.close();
  const lookups: string[] = [];
  const stop = listenRoutes(hostname, port, (id) => {
    lookups.push(id);
    return undefined;
  });
  try {
    for (
      const line of [
        "CWR1 00000000-0000-7000-8000-000000000000\n",
        "CWR1 00000000-0000-7000-8000-00000000000Z\n",
        "CWR2 00000000-0000-7000-8000-000000000000\n",
      ]
    ) {
      using connection = await Deno.connect({ hostname, port });
      await connection.write(new TextEncoder().encode(line));
      assert.equal(await connection.read(new Uint8Array(1)), null);
    }
    assert.deepEqual(lookups, ["cwp://00000000-0000-7000-8000-000000000000"]);
  } finally {
    stop();
  }
});

Deno.test("short-lived connections do not stop route acceptance", async () => {
  using listener = Deno.listen({ hostname: "127.0.0.1", port: 0 });
  let calls = 0;
  const next = acceptRoute({
    accept() {
      if (++calls === 1) {
        return Promise.reject(new Deno.errors.NotConnected("peer closed"));
      }
      return listener.accept();
    },
  });
  using client = await Deno.connect({
    hostname: "127.0.0.1",
    port: listener.addr.port,
  });
  using accepted = await next;
  assert.equal(accepted?.remoteAddr.port, client.localAddr.port);
  assert.equal(calls, 2);
  await assert.rejects(
    acceptRoute({ accept: () => Promise.reject(new Error("unexpected")) }),
    /unexpected/,
  );
});
