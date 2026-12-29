// Public routing information only. Read exactly the prefix, leaving even a
// coalesced TLS ClientHello untouched. Never accept a dial address on the wire.
const prefix =
  /^CWR1 ([0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12})\n$/;

// A peer can close before accept finishes resolving the remote address.
// Retry that peer-level failure without swallowing listener shutdown or faults.
export async function acceptRoute(listener: Pick<Deno.TcpListener, "accept">) {
  while (true) {
    try {
      return await listener.accept();
    } catch (error) {
      if (
        error instanceof Deno.errors.NotConnected ||
        error instanceof Deno.errors.ConnectionAborted ||
        error instanceof Deno.errors.ConnectionReset
      ) continue;
      if (
        error instanceof Deno.errors.BadResource ||
        error instanceof Deno.errors.Interrupted
      ) return;
      throw error;
    }
  }
}

export function listenRoutes(
  hostname: string,
  port: number,
  lookup: (id: string) => number | undefined,
) {
  const listener = Deno.listen({ hostname, port });
  const active = new Set<Deno.TcpConn>();
  async function relay(client: Deno.TcpConn) {
    active.add(client);
    const deadline = setTimeout(() => client[Symbol.dispose](), 5000);
    let backend;
    try {
      const header = new Uint8Array(42);
      let offset = 0;
      while (offset < header.length) {
        const n = await client.read(header.subarray(offset));
        if (!n) return;
        offset += n;
      }
      clearTimeout(deadline);
      const match = prefix.exec(
        new TextDecoder("utf-8", { ignoreBOM: true }).decode(header),
      );
      if (!match) return;
      const target = lookup("cwp://" + match[1]);
      if (!target || target === listener.addr.port) return;
      backend = await Deno.connect({ hostname: "127.0.0.1", port: target });
      await Promise.race([
        client.readable.pipeTo(backend.writable),
        backend.readable.pipeTo(client.writable),
      ]);
    } catch {
      // Unknown, unavailable and disconnected routes all close silently.
    } finally {
      clearTimeout(deadline);
      active.delete(client);
      client[Symbol.dispose]();
      backend?.[Symbol.dispose]();
    }
  }
  let closed = false;
  void (async () => {
    while (true) {
      const client = await acceptRoute(listener);
      if (!client) return;
      if (closed) {
        client.close();
        return;
      }
      void relay(client);
    }
  })();
  return () => {
    closed = true;
    listener.close();
    for (const client of active) client[Symbol.dispose]();
  };
}
