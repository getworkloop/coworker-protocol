// A local operator connects once for one snapshot. No commands or chat data
// cross this socket. The caller must hold the room lock before binding.
function address(graph: string) {
  const path = graph + "/status.sock";
  if (new TextEncoder().encode(path).length >= 104) {
    throw Error("Status socket path too long");
  }
  return { transport: "unix", path } as const;
}

export function serveStatus(
  folder: string,
  request: () => void,
  writes: () => number,
) {
  const graph = Deno.realPathSync(folder);
  const endpoint = address(graph);
  try {
    if (!Deno.lstatSync(endpoint.path).isSocket) {
      throw Error("Expected a socket at " + endpoint.path);
    }
    Deno.removeSync(endpoint.path);
  } catch (e) {
    if (!(e instanceof Deno.errors.NotFound)) throw e;
  }
  const listener = Deno.listen(endpoint);
  const instance = crypto.randomUUID();
  const start = performance.now();
  let clients: { client: Deno.UnixConn; pendingWritesAtConnect: number }[] = [];
  (async () => {
    for await (const client of listener) {
      if (clients.length >= 16) {
        client.close();
        continue;
      }
      clients.push({ client, pendingWritesAtConnect: writes() });
      if (clients.length === 1) request();
    }
  })();
  return (counts: number[]) => {
    const [
      durableJobs,
      activeSlots,
      activeMentions,
      interruptedSlots,
      waitingDeliveries,
    ] = counts;
    // The host processes this event only after the previous log request
    // has returned. No host write can overlap the snapshot.
    for (const { client, pendingWritesAtConnect } of clients) {
      const data = new TextEncoder().encode(
        JSON.stringify({
          graph,
          instance,
          state: "running",
          uptimeMs: Math.floor(performance.now() - start),
          durableJobs,
          queuedMentions: durableJobs - activeMentions,
          activeSlots,
          activeMentions,
          interruptedSlots,
          waitingDeliveries,
          pendingWrites: writes(),
          pendingWritesAtConnect,
        }) + "\n",
      );

      // A timed-out operator may already be gone. A failed stream write
      // closes the socket, so only close explicitly after a successful write.
      const writer = client.writable.getWriter();
      void writer.write(data).then(() => writer.close()).catch(() => {});
    }
    clients = [];
  };
}

if (import.meta.main) {
  if (Deno.args.length !== 1) {
    console.error("Usage: deno run -A status.ts ROOM");
    Deno.exit(2);
  }
  const timer = setTimeout(() => {
    console.error("Host status timed out");
    Deno.exit(1);
  }, 5000);
  try {
    const graph = Deno.realPathSync(Deno.args[0]);
    using socket = await Deno.connect(address(graph));
    const snapshot = await new Response(socket.readable).json();
    if (snapshot.graph !== graph) throw Error("Wrong graph");
    console.log(JSON.stringify(snapshot));
  } catch (e) {
    console.error(
      "Host status unavailable:",
      e instanceof Error ? e.message : "connection failed",
    );
    Deno.exitCode = 1;
  } finally {
    clearTimeout(timer);
  }
}
