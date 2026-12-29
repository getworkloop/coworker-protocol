import assert from "node:assert/strict";
import { listenRoutes } from "./route.ts";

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
