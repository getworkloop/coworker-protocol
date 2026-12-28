import { printData, readData } from "./wire.ts";
import { createHash } from "node:crypto";
import { homedir } from "node:os";
import { join } from "node:path";
import { DatabaseSync } from "node:sqlite";
import { readTicket, type Recovery } from "./restart.ts";
// One local connection per request. Only the host holding the room lock
// can replace stale sockets. The status endpoint never reads commands.
function address(graph: string, control: boolean, rbel: boolean) {
  const path = graph +
    (rbel
      ? (control ? "/c.rbel" : "/s.rbel")
      : (control ? "/control.sock" : "/status.sock"));
  if (new TextEncoder().encode(path).length >= 104) {
    throw Error("Operator socket path too long");
  }
  return { transport: "unix", path } as const;
}

function listen(graph: string, control: boolean, rbel: boolean) {
  const endpoint = address(graph, control, rbel);
  try {
    if (!Deno.lstatSync(endpoint.path).isSocket) {
      throw Error("Expected a socket at " + endpoint.path);
    }
    Deno.removeSync(endpoint.path);
  } catch (e) {
    if (!(e instanceof Deno.errors.NotFound)) throw e;
  }
  return Deno.listen(endpoint);
}

const commands = { drain: 1, resume: 2 } as const;
type Action = "status" | keyof typeof commands;

export function serveStatus(
  folder: string,
  request: (id: number, action: Action | "switch") => void,
  writes: () => number,
  control: boolean,
  maxConcurrentExecutions: number,
  managed?: Recovery,
  startup?: () => string,
) {
  const graph = Deno.realPathSync(folder);
  if (control && (Deno.statSync(graph).mode! & 0o077)) {
    throw Error("Control requires a private room directory (0700)");
  }
  const instance = crypto.randomUUID();
  const start = performance.now();
  let began: number | undefined;
  let drainId = 0;
  let serial = 0;
  const clients = new Map<
    number,
    { client: Deno.UnixConn; rbel: boolean; pendingWritesAtConnect: number }
  >();
  const tickets = new Map<
    number,
    { action: string; ticket: Awaited<ReturnType<typeof readTicket>> }
  >();
  async function accept(
    client: Deno.UnixConn,
    mutable: boolean,
    rbel: boolean,
  ) {
    if (clients.size >= 16) return client.close();
    const id = ++serial;
    clients.set(id, { client, rbel, pendingWritesAtConnect: writes() });
    if (!mutable) return request(id, "status");
    const timer = setTimeout(() => client.close(), 5000);
    try {
      const command = new Uint8Array(1);
      if (await client.read(command) !== null) {
        if (command[0] === commands.drain) return request(id, "drain");
        if (command[0] === commands.resume) return request(id, "resume");
        const action = ["seal", "exit", "open"][command[0] - 3];
        if (action && managed) {
          tickets.set(id, { action, ticket: await readTicket(client) });
          return request(id, "switch");
        }
      }
      client.close();
    } catch {
      // A stalled or abandoned control connection cannot issue a command.
      try {
        client.close();
      } catch { /* already closed */ }
    } finally {
      clearTimeout(timer);
    }
    clients.delete(id);
  }
  for (const mutable of control ? [false, true] : [false]) {
    // Old release tools connect to the .sock endpoints without negotiation.
    for (const rbel of [true, false]) {
      const listener = listen(graph, mutable, rbel);
      (async () => {
        while (true) {
          // macOS can report EINVAL when a client disappears before accept.
          const client = await listener.accept().catch((error) => {
            if (
              Deno.build.os === "darwin" && error instanceof TypeError &&
              error.message.includes("os error 22")
            ) return listener.accept();
            throw error;
          });
          void accept(client, mutable, rbel);
        }
      })();
    }
  }

  function transition(
    id: number,
    state: string,
    position: number,
    counts: number[],
  ) {
    const entry = tickets.get(id);
    tickets.delete(id);
    if (
      !entry || !managed || !Number.isSafeInteger(position) || position < 1 ||
      writes() || counts.some((n) => n !== 0)
    ) return null;
    const { action, ticket } = entry;
    if (
      ticket.instance !== instance || ticket.drainId !== BigInt(drainId) ||
      ticket.position !== BigInt(position)
    ) return null;
    return managed.transition(action, instance, drainId, state, position);
  }
  function report(
    id: number,
    state: string,
    counts: number[],
    position: number | null,
  ) {
    const { client, rbel, pendingWritesAtConnect } = clients.get(id)!;
    clients.delete(id);
    const now = performance.now();
    if (state === "running") began = undefined;
    else if (began === undefined) {
      began = now;
      drainId++;
    }
    const [
      durableJobs,
      activeSlots,
      activeMentions,
      interruptedSlots,
      waitingDeliveries,
    ] = counts;
    const data = new TextEncoder().encode(
      (rbel ? printData : JSON.stringify)({
        graph,
        instance,
        release: managed?.release,
        database: managed?.database,
        snapshotStartup: managed?.database === "launch-v4.sqlite"
          ? startup?.()
          : undefined,
        state,
        uptimeMs: Math.floor(now - start),
        drainId: began === undefined ? null : drainId,
        drainElapsedMs: began === undefined ? null : Math.floor(now - began),
        frozenPosition: position,
        durableJobs,
        queuedMentions: durableJobs - activeMentions,
        maxConcurrentExecutions,
        activeSlots,
        activeMentions,
        interruptedSlots,
        waitingDeliveries,
        pendingWrites: writes(),
        pendingWritesAtConnect,
      }) + "\n",
    );
    // A failed stream write closes the socket.
    const writer = client.writable.getWriter();
    void writer.write(data).then(() => writer.close()).catch(() => {});
  }
  async function acknowledgeExit(id: number) {
    const { client } = clients.get(id)!;
    const writer = client.writable.getWriter();
    await writer.write(new TextEncoder().encode("exiting\n"));
    await writer.close();
  }
  return { report, transition, acknowledgeExit };
}

// Only the local operator reads metadata. Keep filesystem and SQLite reads
// out of the host's event loop and never include keys, hashes or errors.
export function snapshotDetails(
  graph: string,
  release: string,
  startup: unknown,
) {
  const name = createHash("sha256").update(graph).update("\0").update(release)
    .digest("hex");
  const dir = join(homedir(), ".teamworkloop-launch-host", "snapshots", name);
  const exists = (name: string) => {
    try {
      return Deno.statSync(join(dir, name)).isFile;
    } catch {
      return false;
    }
  };
  const read = (name: string) => {
    try {
      return JSON.parse(Deno.readTextFileSync(join(dir, name))) ?? {};
    } catch {
      return {};
    }
  };
  const meta = read("verified.json");
  const refresh = read("refresh.json");
  const natural = (n: unknown): n is number =>
    Number.isSafeInteger(n) && Number(n) >= 0;
  const now = Math.floor(Date.now() / 1000);
  const age = (n: unknown) => natural(n) && n <= now ? now - n : null;
  const position = natural(meta.position) && meta.position > 0
    ? meta.position
    : null;
  let head: number | null = null;
  try {
    const db = new DatabaseSync(join(graph, "launch-v4.sqlite"), {
      readOnly: true,
    });
    try {
      const n = db.prepare("SELECT max(position) AS n FROM log").get()?.n;
      if (natural(n)) head = n;
    } finally {
      db.close();
    }
  } catch { /* Status stays available during a lock or a switch. */ }
  const available = exists("state") && exists("key");
  const state = exists("disabled")
    ? "disabled"
    : !available
    ? "missing"
    : position === null || age(meta.built) === null ||
        (head !== null && head < position)
    ? "invalid"
    : "present";
  return {
    state,
    startup: typeof startup === "string" &&
        ["restored", "replay", "verified", "full"].includes(startup)
      ? startup
      : "unknown",
    position,
    head,
    outstandingEntries:
      position !== null && head !== null && head >= position &&
        state === "present"
        ? head - position
        : null,
    ageSeconds: age(meta.built),
    refresh: ["running", "failed", "current", "published", "disabled"].includes(
        refresh.status,
      )
      ? refresh.status
      : "unknown",
    refreshAgeSeconds: age(refresh.finished ?? refresh.started),
    consecutiveFailures: natural(refresh.failures) ? refresh.failures : null,
    lastFailureAgeSeconds: age(refresh.lastFailure),
  };
}

export async function inspect(folder: string, action: Action = "status") {
  const graph = Deno.realPathSync(folder);
  let rbel = true;
  using socket = await Deno.connect(address(graph, action !== "status", true))
    .catch((error) => {
      if (
        !(error instanceof Deno.errors.NotFound ||
          error instanceof Deno.errors.ConnectionRefused)
      ) throw error;
      rbel = false;
      return Deno.connect(address(graph, action !== "status", false));
    });
  if (action !== "status") await socket.write(Uint8Array.of(commands[action]));
  const response = new Response(socket.readable);
  const snapshot = rbel
    ? readData(await response.text())
    : await response.json();
  if (snapshot.graph !== graph) throw Error("Wrong graph");
  if (
    action === "status" && snapshot.database === "launch-v4.sqlite" &&
    typeof snapshot.release === "string"
  ) {
    try {
      snapshot.snapshot = snapshotDetails(
        graph,
        snapshot.release,
        snapshot.snapshotStartup,
      );
    } catch { /* Optional metadata must not block status or maintenance. */ }
  }
  if (action === "status" && typeof snapshot.release === "string") {
    const build = releaseDetails(snapshot.release);
    if (build) snapshot.build = build;
  }
  return snapshot;
}

// Older releases have no manifest. Never make maintenance depend on it.
export function releaseDetails(release: string) {
  try {
    const path = join(release, "graph-release.json");
    const stat = Deno.lstatSync(path);
    if (!stat.isFile || stat.size > 4096) return;
    const { commit, built, binarySha256, cwrSha256, patches } = JSON.parse(
      Deno.readTextFileSync(path),
    );
    const hash = (s: unknown) =>
      typeof s === "string" && /^[a-f0-9]{64}$/.test(s);
    if (
      typeof commit === "string" && /^[a-f0-9]{40}$/.test(commit) &&
      typeof built === "string" && Number.isFinite(Date.parse(built)) &&
      hash(binarySha256) && hash(cwrSha256) && patches &&
      typeof patches === "object" && !Array.isArray(patches) &&
      Object.values(patches).every(hash)
    ) return { commit, built, binarySha256, cwrSha256, patches };
  } catch { /* Optional metadata. */ }
}

if (import.meta.main) {
  const rbel = Deno.args[0] === "--rbel";
  const args = rbel ? Deno.args.slice(1) : Deno.args;
  const [folder, action = "status", limit] = args;
  const format = rbel ? printData : JSON.stringify;
  const wait = action === "wait";
  if (
    !folder || (wait
      ? args.length !== 3 || !/^[1-9]\d*$/.test(limit) ||
        Number(limit) > 2147483647
      : args.length > 2 ||
        (action !== "status" && action !== "drain" && action !== "resume"))
  ) {
    console.error(
      "Usage: deno run -A status.ts [--rbel] ROOM [status | drain | resume | wait TIMEOUT_MS]",
    );
    Deno.exit(2);
  }
  let latest: Awaited<ReturnType<typeof inspect>>;
  const timer = setTimeout(() => {
    if (latest) console.log(format(latest));
    console.error(
      "Operator timed out. Check status before retrying. No work was cancelled.",
    );
    Deno.exit(1);
  }, wait ? Number(limit) : 5000);
  try {
    const command = action === "drain" || action === "resume"
      ? action
      : "status";
    latest = await inspect(folder, command);
    while (wait && latest.state === "draining") {
      await new Promise((resolve) => setTimeout(resolve, 250));
      const next = await inspect(folder);
      if (next.instance !== latest.instance) {
        throw Error("Host changed while waiting");
      }
      if (next.state !== "running" && next.drainId !== latest.drainId) {
        throw Error("Drain changed while waiting");
      }
      latest = next;
    }
    console.log(format(latest));
    if (wait && latest.state !== "drained") Deno.exitCode = 1;
    if (command !== "status" && latest.state === "restarting") {
      console.error(
        "Recovery in progress. Finish or roll back the release switch.",
      );
      Deno.exitCode = 1;
    }
  } catch (e) {
    console.error(
      "Host operation unavailable:",
      e instanceof Error ? e.message : "connection failed",
    );
    Deno.exitCode = 1;
  } finally {
    clearTimeout(timer);
  }
}
