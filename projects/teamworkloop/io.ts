import { ConnectionMetrics } from "./connection_metrics.ts";
import { intentSection, validBullets } from "./intent.ts";
import { managerRequest, setupOperator } from "./customer_setup.ts";
import { existingGraph } from "./existing_graph.ts";
import { bindPage, resolveFields } from "./hosted_refs.ts";
import { Projects } from "./projects.ts";
import { UuidRefs } from "./uuid_refs.ts";
import { graphBase } from "./graph_base.ts";
import { dialRoom } from "./room_host.ts";
import {
  type MessageRequest,
  printEvent,
  readRequest,
} from "./graph_protocol.ts";
import {
  printData,
  printValue,
  readCall,
  readData,
  storeCommand,
} from "./wire.ts";
import { watchStore } from "./slow_store.ts";
import { MentionTiming } from "./latency.ts";
import { activityNote } from "./activity.ts";
import { ReplayWindow } from "./resume.ts";
import { recovery } from "./restart.ts";
import { Attachments } from "./attachments.ts";
import { serveStatus } from "./status.ts";
import { checkpoint, commit, deliveryPlan } from "./codex_checkpoint.ts";
import {
  checkpointKey,
  coordinationPage,
  type Delivery,
  DeliveryFailure,
  type DiscoveryPage,
  failureMessages,
  printable,
  usableText,
  WorkerTransport,
} from "./worker_transport.ts";
// OS services for the RBel documents. Only the local interpreter writes
// commands. Network lines are data returned by "event" or "read".
import { type ChildProcessWithoutNullStreams, spawn } from "node:child_process";
import { createInterface } from "node:readline";
import { connect, createServer, type TLSSocket } from "node:tls";
import { backup, DatabaseSync } from "node:sqlite";
import { resolve } from "node:path";
import process from "node:process";
import { setImmediate } from "node:timers/promises";
let attachments: Attachments;
let requestLine: ReturnType<typeof readRequest> | undefined;
const here = import.meta.dirname!;
Deno.umask(0o077);
const args = Deno.args;
const prog = args.shift();
if (!prog || !/^[a-z_]+$/.test(prog)) {
  throw Error("Expected an RBel document name");
}
const existing = prog === "chat" && args[0] === "existing"
  ? existingGraph(Deno.env.get("TEAMWORKLOOP_EXISTING") ?? "")
  : undefined;
if (existing) {
  if (args.length !== 1) {
    throw Error("Expected one existing graph registration");
  }
  Deno.env.delete("TEAMWORKLOOP_EXISTING");
  args.splice(
    0,
    args.length,
    "host",
    existing.room,
    "--assistant",
    "--bind",
    "127.0.0.1",
    "--port",
    String(existing.port),
    "--existing",
  );
  Deno.env.set("TEAMWORKLOOP_CODEX_WORKSPACE", existing.files);
  Deno.env.set("TEAMWORKLOOP_GRAPH_BASE", existing.base);
}
const hosting = prog === "chat" && args[0] === "host";
function executionLimit() {
  const raw = Deno.env.get("TEAMWORKLOOP_MAX_CONCURRENT_EXECUTIONS");
  if (raw === undefined) return 4;
  const limit = Number(raw);
  if (!/^[0-9]+$/.test(raw) || !Number.isSafeInteger(limit) || limit < 1) {
    throw Error(
      "TEAMWORKLOOP_MAX_CONCURRENT_EXECUTIONS must be a positive safe integer",
    );
  }
  return limit;
}
const maxConcurrentExecutions = hosting ? executionLimit() : 0;
let coordination = false;
const managedStart = hosting && args.includes("--managed");
if (
  managedStart && (!args.includes("--control") || !args.includes("--assistant"))
) {
  throw Error("Managed startup requires assistant and control");
}
let publicBase: string | undefined;
let projects: Projects | undefined;
let uuidRefs: UuidRefs | undefined;
let graphId: string;
let lockedRoom: string | undefined;
let checkedStore: string | undefined;
function checkAdmission(state: string) {
  if (
    hosting &&
    (!checkedStore || state !== (managed?.position ? "restarting" : "running"))
  ) {
    throw Error("Missing or inconsistent recovery handshake");
  }
}
const codexHome = Deno.env.get("TEAMWORKLOOP_CODEX_HOME");
if (
  prog === "chat" && args[0] === "host" && args.includes("--assistant") &&
  !codexHome?.startsWith("/")
) {
  throw Error(
    "Set TEAMWORKLOOP_CODEX_HOME to an absolute path for the shared Codex account",
  );
}
// Consume before spawning children. Managed rooms must never inherit management.
const graphDirectory = hosting && Deno.env.get("TEAMWORKLOOP_GRAPH_SERVER_DIR");
Deno.env.delete("TEAMWORKLOOP_GRAPH_SERVER_DIR");
let graphChat:
  | import("../../areas/cwr/graph-server/chat.ts").GraphChat
  | undefined;
const bin = resolve(here, "../rbel-log/target/debug/rbel-log");
const app = spawn(bin, [":memory:", here + "/" + prog + ".rbel.md"], {
  cwd: resolve(here, "../.."),
  stdio: ["pipe", "pipe", "inherit"],
});
const temps = new Set<string>();
const locks: Deno.FsFile[] = [];
const subscribed = new Set<number>();
const sockets = new Map<number, TLSSocket>();
const readers = new Map<number, AsyncIterator<string>>();
const children = new Map<number, ChildProcessWithoutNullStreams>();

app.stdin.on("error", () => {});
let serial = 0;
function temp() {
  const dir = Deno.makeTempDirSync();
  temps.add(dir);
  return dir;
}
let closing: Promise<void> | undefined;
function closeGraphs() {
  return closing ??= graphChat?.close();
}
function cleanup() {
  watched = -1;
  projects?.close();
  uuidRefs?.close();
  uuidRefs = undefined;
  for (const child of children.values()) child.kill();
  app.kill();
  for (const dir of temps) Deno.removeSync(dir, { recursive: true });
}
for (const sig of ["SIGTERM", "SIGINT"] as const) {
  Deno.addSignalListener(sig, async () => {
    await closeGraphs();
    cleanup();
    Deno.exit();
  });
}
// Host line arrival to dispatch, including lines held during history replay.
const arrivals = new WeakMap<unknown[], number>();
let lineWaitMs: number | undefined;
let storeStart: number | undefined;
let storeKind = "";
let queue: unknown[][] = [];
const pages: number[] = [];
let pageDue = false;
let scheduleTimer: ReturnType<typeof setTimeout> | undefined;
let wake: (() => void) | undefined;
function emit(...row: unknown[]) {
  if (row[0] === "line") arrivals.set(row, performance.now());
  if (row[0] === "history-page") pages.push(Number(row[1]));
  else queue.push(row);
  wake?.();
  wake = undefined;
}
// Host only. Never pass socket errors, peer addresses or wire data to stderr.
type Stage = "invitation" | "history" | "ready" | "rejected";
type HistoryTask = [rooms: number[], offset: number];
type DesktopHistory = {
  member: string;
  rooms: Set<number>;
  tasks: HistoryTask[];
  recent?: number;
  resume: boolean;
  lines: unknown[][];
  deferred?: unknown[][];
  deferredSize?: number;
};
const connections = new Map<
  number,
  {
    stage: Stage;
    firstLine?: "partial" | "queued" | "dispatched";
    since: number;
    metrics: ConnectionMetrics;
    desktop?: boolean;
    rbel?: boolean;
    terminal?: boolean;
    replay?: string[];
    recent?: number;
    recentRoom?: number;
    history?: DesktopHistory;
    opening?: unknown[][];
    following?: string;
    attention?: boolean;
    liveReactions?: Set<string>;
  }
>();
function diagnostic(
  connection: number,
  event:
    | "tls_failed"
    | "tls_timeout"
    | "invitation_timeout"
    | "rejected"
    | "authenticated"
    | "ready"
    | "disconnected"
    | "socket_error",
  stage?: Stage,
  historyMs?: number,
) {
  const pending = event === "disconnected" && stage === "invitation"
    ? connections.get(connection)
    : undefined;
  console.error(JSON.stringify({
    time: new Date().toISOString(),
    connection,
    firstLine: pending ? pending.firstLine ?? "none" : undefined,
    invitationMs: pending
      ? Math.round(performance.now() - pending.since)
      : undefined,
    event,
    stage,
    historyMs,
    ...(event === "ready"
      ? connections.get(connection)?.metrics.ready
      : undefined),
  }));
}

// Deno can complete a handshake after reporting a timeout on the same socket.
const socketIds = new WeakMap<TLSSocket, number>();
function socketId(socket: TLSSocket) {
  const existing = socketIds.get(socket);
  if (existing !== undefined) return existing;
  const id = ++serial;
  socketIds.set(socket, id);
  return id;
}

function lines(socket: TLSSocket, live: boolean) {
  const id = socketId(socket);
  sockets.set(id, socket);
  socket.on("error", () => socket.destroy());
  socket.on("close", () => {
    sockets.delete(id);
    subscribed.delete(id);
  });
  if (!live) {
    readers.set(id, createInterface({ input: socket })[Symbol.asyncIterator]());
    return id;
  }
  socket.setTimeout(10000, () => socket.destroy());
  let buffer = "", pending = 0;
  socket.setEncoding("utf8");
  socket.on("data", (part: string) => {
    buffer += part;
    const state = connections.get(id);
    if (state?.stage === "invitation" && !state.firstLine && part.length) {
      state.firstLine = "partial";
    }
    let end;
    while ((end = buffer.indexOf("\n")) >= 0) {
      if (end > 16 * 1024 * 1024) {
        socket.destroy();
        return;
      }
      if (++pending >= 128) socket.pause();
      socket.setTimeout(0);
      if (state?.firstLine === "partial") state.firstLine = "queued";
      emit("line", id, buffer.slice(0, end).replace(/\r$/, ""));
      buffer = buffer.slice(end + 1);
    }
    if (buffer.length > 16 * 1024 * 1024) socket.destroy();
  });
  socket.on("close", () => emit("closed", id));
  socket.on("consumed", () => {
    if (--pending === 64) socket.resume();
  });
  return id;
}
function writeSocket(socket: TLSSocket, lines: string) {
  if (socket.writableLength > 64 * 1024 * 1024) {
    socket.destroy();
    return false;
  }
  return socket.write(lines);
}

// Publish refs only for rows already selected for this Desktop reader.
// Keep existing private transport slots intact, including optional fields.
function desktopRefs(frame: unknown[]) {
  if (!uuidRefs) return;
  const [kind, id] = frame;
  if (kind === "history-page-v1" || kind === "history-watch-v1") {
    for (const row of frame[6] as unknown[][]) desktopRefs(row);
  } else if (kind === "message" && Array.isArray(id) && id[1] === "message") {
    frame[12] = uuidRefs.ref("messages", id[2]);
  } else if (kind === "conversation" && Array.isArray(id)) {
    const row = [...id];
    row[7] = uuidRefs.ref("conversations", row[0]);
    frame[1] = row;
  } else if (kind === "desktop-v2" && frame[10] === "typing-v1") {
    frame[12] = uuidRefs.graphRef;
  }
}

const windows = new Map<string, ReplayWindow>();
function messageLine(
  room: number,
  [author, text, , ref, source, posted, files, work, version, scheduledBy]:
    unknown[],
  rbel = false,
) {
  const frame = [
    "message",
    ref,
    author,
    text,
    Array.isArray(source) && source.length ? source : null,
    null,
    room,
    posted,
    files,
    ...(scheduledBy
      ? [work ?? null, version ?? null, scheduledBy]
      : version
      ? [work ?? null, version]
      : work
      ? [work]
      : []),
  ];
  if (!rbel) desktopRefs(frame);
  return (rbel ? printEvent(frame) : JSON.stringify(frame)) + "\n";
}
function mark(peer: number, window: ReplayWindow) {
  const socket = sockets.get(peer);
  if (socket) {
    writeSocket(socket, JSON.stringify(["cursor", window.cursor]) + "\n");
  }
}

// The same authorized rows as history-for in chat.rbel.md. Project them
// directly to Desktop v2 frames, omitting quoted text and live receipts.
async function desktopHistory(
  socket: TLSSocket,
  room: number,
  rows: unknown[],
) {
  const state = connections.get(socketId(socket));
  if (state) state.metrics.messagesReplayed += rows.length;
  const rbel = state?.rbel;
  let batch = "", count = 0;
  for (const row of rows) {
    if (socket.destroyed) return;
    if (!Array.isArray(row)) throw Error("Invalid history row");
    batch += messageLine(room, row, rbel);
    if (++count === 32 || batch.length >= 65536) {
      // Yield under pressure without waiting indefinitely on a slow reader.
      if (!writeSocket(socket, batch)) await setImmediate();
      batch = "";
      count = 0;
    }
  }
  if (batch && !socket.destroyed) writeSocket(socket, batch);
}

async function readHistoryPage(
  member: string,
  [conversations, startOffset]: HistoryTask,
  contended: boolean,
  store = watched,
  recent?: number,
) {
  const request = storeCommand(["history-turn", {
    member,
    conversations,
    offset: recent ?? startOffset,
    mode: recent !== undefined ? "recent" : contended ? "busy" : "normal",
  }]);
  const start = performance.now();
  await call("write", store, request, "history-pages");
  const reply = await call("read", store);
  const storeMs = Math.round(performance.now() - start);
  if (store !== watched && storeMs >= 500) {
    console.error(JSON.stringify({
      time: new Date().toISOString(),
      event: "store_timing",
      operation: "history-pages",
      snapshot: true,
      storeMs,
    }));
  }
  if (!reply) throw Error("History unavailable");
  const [kind, cursor, ...batch] = readCall(reply);
  if (
    kind !== "history-turn" || !Array.isArray(cursor) || !batch.length ||
    batch.length > conversations.length
  ) {
    throw Error("Invalid history batch");
  }
  const [pending, offset] = cursor;
  if (recent !== undefined) {
    if (!Array.isArray(batch[0])) throw Error("Invalid recent history");
    const [room, next, ...rows] = batch[0];
    if (
      cursor.length !== 2 || !Array.isArray(pending) || pending.length ||
      !Number.isSafeInteger(offset) || offset < 0 ||
      conversations.length !== 1 ||
      room !== conversations[0] || next !== 0 || rows.length > 32
    ) throw Error("Invalid recent history");
    return { pages: [[room, rows]] as [number, unknown[]][], before: offset };
  }
  const consumed = batch.length - (offset ? 1 : 0);
  if (
    cursor.length !== 2 || !Array.isArray(pending) ||
    !Number.isSafeInteger(offset) || offset < 0 ||
    pending.length !== conversations.length - consumed ||
    pending.some((room, i) => room !== conversations[i + consumed])
  ) throw Error("Invalid history continuation");
  let remaining = 32;
  const pages: [number, unknown[]][] = [];
  for (const [i, page] of batch.entries()) {
    if (!Array.isArray(page)) throw Error("Invalid history page");
    const [room, next, ...rows] = page;
    remaining -= rows.length;
    if (
      room !== conversations[i] || remaining < 0 ||
      (i === batch.length - 1 && next !== offset) ||
      (next !== 0 && (i !== batch.length - 1 || !rows.length ||
        next !== (i ? 0 : startOffset) + rows.length))
    ) {
      throw Error("Invalid history cursor");
    }
    pages.push([room, rows]);
  }
  return { pages, next: pending.length ? cursor as HistoryTask : undefined };
}

// One warm evaluator by default. Each additional evaluator owns a full
// graph, so never derive the limit from the number of available CPUs.
const availableReaders: number[] = [];
const readerCount = Deno.env.get("TEAMWORKLOOP_SNAPSHOT_READERS") ?? "1";

// A large log can take longer than a normal query just to open. Match
// the process pool's replay budget, leaving page and pin deadlines alone.
const readerStartupMs = 1_200_000;
const readerRetryMs = 30_000;

async function warmReader(store: number) {
  const writer = children.get(store);
  if (
    watched !== store || !writer || writer.exitCode !== null ||
    writer.signalCode !== null || writer.killed
  ) return;
  const retry = () => {
    if (watched !== store) return;
    console.error("Snapshot reader unavailable; retrying in 30 seconds");
    setTimeout(() => void warmReader(store), readerRetryMs);
  };
  let id: number;
  try {
    id = start(
      [bin, "--project-reader", ...writer.spawnargs.slice(2)],
      here,
      {},
      false,
    );
  } catch {
    retry();
    return;
  }
  const child = children.get(id)!;
  // Only close schedules replacement, whether startup, pin, an active
  // query or an idle reader failed. Never overlap two copies in one slot.
  child.once("close", () => {
    const index = availableReaders.indexOf(id);
    if (index >= 0) availableReaders.splice(index, 1);
    children.delete(id);
    readers.delete(id);
    retry();
  });
  try {
    if (await read(id, readerStartupMs) !== "(ready)") {
      throw Error("Reader unavailable");
    }
    if (children.has(id)) availableReaders.push(id);
  } catch {
    await stop(id);
  }
}

// Called between host events. No send can be admitted between the writer
// position check and the reader's pin. Reject a different log prefix.
async function pinReaders(count: number) {
  if (!availableReaders.length) return [];
  const ids = availableReaders.splice(0, count);
  await call("write", watched, "(log-position)", "log-position");
  const [op, position] = readCall(await call("read", watched));
  if (op !== "log-position" || !Number.isSafeInteger(position)) {
    throw Error("Invalid writer position");
  }
  const pins = await Promise.all(ids.map(async (id) => {
    try {
      await call("write", id, "(pin)");
      const [kind, pinned] = readCall(await read(id, 5000) ?? "");
      if (kind === "pin" && position === pinned) return id;
    } catch {
      // A stale or dead reader cannot contribute even one page.
    }
    void stop(id);
  }));
  return pins.filter((id): id is number => id !== undefined);
}

async function replaySnapshot(
  ids: number[],
  peer: number,
  history: DesktopHistory,
) {
  const socket = sockets.get(peer);
  try {
    if (!socket) return;
    // Follow one validated continuation while an earlier task drains.
    // Each evaluator has one pipe and at most two pages outstanding.
    // Only the head publishes, including when the socket is backpressured.
    const tasks = history.tasks.values();
    const launch = (id: number) => {
      const task = tasks.next();
      if (task.done) return;
      const read = (cursor: HistoryTask) =>
        readHistoryPage(history.member, cursor, false, id, history.recent);
      const first = read(task.value);
      const second = first.then((page) =>
        !socket.destroyed && page.next ? read(page.next) : undefined
      );
      // Observe failures even while an earlier room is draining.
      void second.catch(() => socket.destroy());
      return { id, read, first, second };
    };
    const pending = ids.map(launch);
    while (pending.length) {
      const slot = pending.shift();
      if (!slot) continue;
      const { id, read, first, second } = slot;
      let current: typeof second = first;
      let ahead: typeof second | undefined = second;
      while (true) {
        const page = await current;
        if (!page || socket.destroyed) break;
        if (socket.writableNeedDrain) {
          await new Promise<void>((resolve) => {
            const done = () => {
              clearTimeout(timeout);
              socket.off("drain", done);
              socket.off("close", done);
              resolve();
            };
            const timeout = setTimeout(() => socket.destroy(), 30000);
            socket.once("drain", done);
            socket.once("close", done);
          });
        }
        if (socket.destroyed) break;
        for (const [room, rows] of page.pages) {
          if (page.before !== undefined) {
            writeSocket(
              socket,
              JSON.stringify(["history-before", room, page.before]) + "\n",
            );
          }
          await desktopHistory(socket, room, rows);
        }
        if (socket.destroyed || !page.next) break;
        current = ahead ?? read(page.next);
        ahead = undefined;
      }
      // Drain speculative replies before returning a pipe on disconnect.
      if (ahead) await ahead;
      if (!socket.destroyed) pending.push(launch(id));
    }
    if (!socket.destroyed) emit("snapshot-ready", peer);
  } catch {
    // Discard in-flight pipes on failure. Never recycle a partially read response.
    socket?.destroy();
    await Promise.all(ids.map(stop));
    return;
  } finally {
    for (const id of ids) {
      if (children.get(id)?.exitCode === null) availableReaders.push(id);
    }
  }
}

// Each reader has at most one page queued. The interpreter is waiting for
// its next event here, so the page has exclusive use of the store pipe.
async function nextEvent(poll = false): Promise<unknown[]> {
  while (true) {
    if (!queue.length && !pages.length) {
      if (poll) return ["idle"];
      await new Promise<void>((ok) => wake = ok);
    }
    // Alternate normal work and pages under contention. An arriving send
    // needn't wait for one page from every reconnecting client.
    if (queue.length && !pageDue) {
      const row = queue.shift()!;
      if (row[0] === "snapshot-ready") {
        const peer = Number(row[1]);
        const connection = connections.get(peer);
        const history = connection?.history;
        if (!connection || !history?.deferred || !sockets.has(peer)) continue;
        delete connection.history;
        for (const frame of history.deferred) await call("frame", peer, frame);
        queue = history.lines.concat(queue);
        return ["history-ready", peer, history.member, history.resume];
      }
      if (row[0] === "line") {
        const peer = Number(row[1]);
        const state = connections.get(peer);
        // Until first dispatch, all buffered lines belong to an unopened
        // session. Keep the close event and all previously dispatched sessions.
        if (
          state?.stage === "invitation" && state.firstLine === "queued" &&
          !sockets.has(peer)
        ) continue;
        // Apply the same socket backpressure during async authentication
        // follow-up as during replay. RBEL decides when to release input.
        if (state?.opening) {
          state.opening.push(row);
          continue;
        }
        const history = state?.history;
        if (history) {
          // Hold early subscriptions until ready. Leave socket backpressure
          // in effect until the interpreter consumes each line.
          history.lines.push(row);
          continue;
        }
      }
      pageDue = pages.length > 0;
      return row;
    }
    const contended = pageDue || queue.length > 0 || pages.length > 1;
    pageDue = false;
    const peer = pages.shift()!;
    const socket = sockets.get(peer);
    const connection = connections.get(peer);
    const history = connection?.history;
    if (!socket || socket.destroyed || !history) continue;
    if (socket.writableNeedDrain) {
      socket.once("drain", () => emit("history-page", peer));
      continue;
    }
    const task = history.tasks[0];
    const page = await readHistoryPage(
      history.member,
      task,
      contended,
      watched,
      history.recent,
    );
    for (const [room, rows] of page.pages) {
      if (page.before !== undefined) {
        writeSocket(
          socket,
          JSON.stringify(["history-before", room, page.before]) + "\n",
        );
      }
      await desktopHistory(socket, room, rows);
      if (room !== page.next?.[0][0]) history.rooms.delete(room);
    }
    if (page.next) history.tasks[0] = page.next;
    else history.tasks.shift();
    if (socket.destroyed) continue;
    if (history.rooms.size) {
      emit("history-page", peer);
      continue;
    }
    delete connection.history;
    if (history.lines.length) queue = history.lines.concat(queue);
    return ["history-ready", peer, history.member, history.resume];
  }
}

async function read(id: number, ms = 300000) {
  let timer;
  try {
    return await Promise.race([
      readers.get(id)!.next().then((x) => x.done ? null : x.value),
      new Promise<never>((_, reject) => {
        timer = setTimeout(() => reject(new DeliveryFailure("timeout")), ms);
      }),
    ]);
  } finally {
    clearTimeout(timer);
  }
}
function start(
  cmd: string[],
  cwd: string,
  env: Record<string, string>,
  inherit = true,
) {
  const id = ++serial;
  const child = spawn(cmd[0], cmd.slice(1), {
    cwd,
    env: inherit ? { ...Deno.env.toObject(), ...env } : env,
  });
  children.set(id, child);
  child.stdin.on("error", () => {});
  if (
    managedStart && cmd[1] === "--project" && cmd[3] === checkedStore &&
    cmd[4] === "launch"
  ) {
    snapshotStartup = Deno.env.get("RBEL_GRAPH_CACHE") ? "unknown" : "full";
    // Never forward stderr. Older binaries signal authentication only.
    createInterface({ input: child.stderr }).on("line", (line) => {
      if (line === "snapshot verified") snapshotStartup = "verified";
      if (line === "snapshot miss" || line === "snapshot replay") {
        snapshotStartup = "replay";
      }
      if (line === "snapshot restored") snapshotStartup = "restored";
    });
  } else child.stderr.resume();
  child.on("error", () => child.stdout.destroy());
  child.on("close", () => {
    if (id === watched) emit("exit", id);
  });
  readers.set(
    id,
    createInterface({ input: child.stdout })[Symbol.asyncIterator](),
  );
  return id;
}
// Probe before spawning the writer. A fresh database needs its first
// committed header before a read-only process can attach.
function hasLogHeader(path: string) {
  try {
    const db = new DatabaseSync(path, { readOnly: true });
    try {
      return !!db.prepare("SELECT 1 FROM log WHERE position = 1").get();
    } finally {
      db.close();
    }
  } catch {
    return false;
  }
}

let deferredPool: number | undefined;
function warmPool(store: number) {
  if (Deno.env.get("TEAMWORKLOOP_READER_TRACE") === "1") {
    console.error(
      "Starting read pool " + (store === watched ? "after" : "before") +
        " writer ready",
    );
  }
  // Events queue until chat has accepted the writer and starts its turn loop.
  void openPool(store).catch(() => {
    console.error("Could not start read pool, using serial history");
  });
}

// Transport only. The runtime owns admission, pinning and all reader pipes.
async function openPool(store: number) {
  const args = children.get(store)!.spawnargs;
  const id = start([bin, "--project-pool", ...args.slice(2)], here, {}, false);
  try {
    const ready = await read(id, 1200000);
    if (!ready || !/^ready [0-9]+ [0-9]+ [0-9]+$/.test(ready)) return;
    emit("pool-ready", id);
    if (Deno.env.get("TEAMWORKLOOP_READER_TRACE") === "1") {
      console.error("Read pool " + ready);
    }
    const pipe = readers.get(id)!;
    while (true) {
      const { done, value } = await pipe.next();
      if (done) break;
      const space = value.indexOf(" ");
      if (space < 1) break;
      emit("pool-reply", Number(value.slice(0, space)), value.slice(space + 1));
    }
  } catch {
    // Pipe errors retire the pool just like EOF.
  } finally {
    console.error("Read pool unavailable, using serial history");
    emit("pool-closed", id);
    await stop(id);
  }
}
let watched = -1;
let storeTimer: ReturnType<typeof watchStore> | undefined;
let snapshotStartup = "unknown";
// Host queries are serialized. Treat unknown store operations as possible
// writes until the store acknowledges them.
const readOnly = new Set([
  "list-coworkers",
  "directory",
  "lookup-send",
  "catalog-read",
  "member-row",
  "read-position",
  "undelivered",
  "discover",
  "positions",
  "i2-historyPage",
  "i2-threadSource",
  "history-index",
  "history-attention",
  "history",
  "history-page",
  "history-pages",
  "files",
  "next",
  "pending",
  "stops",
  "jobs",
  "next-time",
  "schedules",
  "get-schedule",
  "job-count",
  "log-position",
]);
let pendingWrites = 0;
let managed: ReturnType<typeof recovery>;
let reportStatus: ReturnType<typeof serveStatus> | undefined;
async function stop(id: number) {
  const p = children.get(id);
  if (p) {
    if (p.exitCode === null && p.signalCode === null && p.pid) {
      const done = new Promise<void>((ok) => p.once("close", () => ok()));
      p.kill();
      const timer = setTimeout(() => p.kill("SIGKILL"), 5000);
      await done;
      clearTimeout(timer);
    }
    children.delete(id);
  }
  sockets.get(id)?.destroy();
  readers.delete(id);
}
function startWorker() {
  return start(
    [
      bin,
      ":memory:",
      resolve(here, "../../areas/cwr/adapters/codex-hosted.rbel.md"),
    ],
    resolve(here, "../.."),
    {},
    false,
  );
}

// Only the first delivery can claim this worker, including a history sync.
// Never prestart Codex or return an assigned worker to the spare slot.
let spareWorker: number | undefined;
function prepareWorker() {
  if (
    !hosting || !args.includes("--assistant") ||
    Deno.env.get("TEAMWORKLOOP_PRESTART_WORKER") === "0"
  ) return;
  try {
    const id = startWorker();
    spareWorker = id;
    const discard = () => {
      if (spareWorker !== id) return;
      spareWorker = undefined;
      readers.delete(id);
      children.delete(id);
    };
    const child = children.get(id)!;
    child.once("error", discard);
    child.once("exit", discard);
  } catch {
    // Optional startup must not prevent the host from serving the room.
  }
}

// Keep one warm Codex and RBel pair per slot. Never share a session across conversations.
const servers = new Map<
  number,
  {
    id: number;
    actor: string;
    client: WorkerTransport;
    busy: boolean;
    cancelled?: symbol;
  }
>();
function validRequestId(value: unknown): value is string {
  return typeof value === "string" && /^[ -~]{1,64}$/.test(value);
}
function messageRequest(request: MessageRequest, admission: string) {
  const { receipt, conversation, message } = request;
  if (
    admission === "observer" || !validRequestId(receipt) ||
    !Number.isSafeInteger(conversation) || conversation < 1 ||
    !Number.isSafeInteger(message) || message < -1
  ) return null;
  // Both legacy sentinels mean there is no target message.
  return message === -1 ? { ...request, message: 0 } : request;
}
const timings = Deno.env.get("TEAMWORKLOOP_MENTION_TIMING") !== "0"
  ? new Map<string, MentionTiming>()
  : undefined;
function finishTiming(
  thread: number,
  source: number,
  outcome: "commentary" | "reply" | "failed" | "stopped",
) {
  const key = thread + ":" + source;
  const timing = timings?.get(key);
  if (!timing) return;
  clearTimeout(timing.timer);
  timings?.delete(key);
  timing.log(outcome);
}
// Serialize graph reads with chat writes through the host event loop.
// One worker operation can be outstanding per active conversation.
const discoveries = new Map<number, (result: DiscoveryPage | null) => void>();
function discover(
  room: number,
  source: number,
  name: string,
  args: Record<string, unknown>,
  operation: "discover" | "coordinate",
) {
  return new Promise<DiscoveryPage | null>((resolve) => {
    if (!uuidRefs && operation === "discover" && name === "cwr_resolve_ref") {
      const fields = resolveFields(publicBase, args);
      if (!fields) return resolve(null);
      args = fields;
    }
    discoveries.set(room, resolve);
    emit(operation, room, source, name, args);
  });
}

// Worker events go through the same serialized host loop as Desktop.
const pendingActions = new Map<number, (result: unknown[]) => void>();
function validReaction(operation: unknown, emoji: unknown) {
  return (operation === "add" || operation === "remove") &&
    typeof emoji === "string" && emoji.length <= 64 &&
    /^\p{RGI_Emoji}$/v.test(emoji);
}
function validObservation(score: unknown, reason: unknown) {
  return typeof score === "number" && Number.isInteger(score) &&
    Math.abs(score) <= 3 &&
    (reason === null ||
      (typeof reason === "string" && reason.trim().length > 0 &&
        reason.length <= 2000));
}
function validSummary(value: unknown) {
  return typeof value === "string" && Array.from(value).length <= 4096;
}

// Check exact input shapes before the private pipe collapses empty records and lists.
function validDetails(action: string, input: Record<string, unknown>) {
  const { conversation, revision, bullet, before, section, text } = input;
  const natural = (n: unknown): n is number =>
    typeof n === "number" && Number.isSafeInteger(n) && n >= 0;
  if (!natural(conversation) || !conversation) return false;
  const size = Object.keys(input).length;
  if (action === "read--conversation_intent") return size === 1;
  if (action === "set--conversation_summary") {
    return size === 1 ||
      (size === 3 && natural(revision) && validSummary(input.summary));
  }
  if (!natural(revision)) return false;
  const validSection = intentSection(section) !== undefined;
  const validText = typeof text === "string" && text.trim().length > 0 &&
    Array.from(text).length <= 16384;
  if (action === "add--intent_bullet") {
    return size === 4 && validSection && validText;
  }
  if (!natural(bullet) || !bullet) return false;
  if (action === "remove--intent_bullet") return size === 3;
  if (action === "move--intent_bullet") return size === 4 && natural(before);
  return action === "edit--intent_bullet" && (validSection || validText) &&
    size === 3 + Number(validSection) + Number(validText);
}

function validWatch(address: string, input: Record<string, unknown>) {
  const { request_id, conversation, instruction } = input;
  const count = Object.keys(input).length;
  if (address === "@notifications--list--watches") return count === 0;
  if (
    typeof request_id !== "string" || !/^[a-zA-Z0-9_-]{1,64}$/.test(request_id)
  ) return false;
  if (address === "@notifications--cancel--watch") return count === 1;
  return address === "@notifications--register--watch" && count === 3 &&
    typeof conversation === "number" && Number.isSafeInteger(conversation) &&
    conversation > 0 &&
    typeof instruction === "string" && instruction.trim().length > 0 &&
    instruction.length <= 4096;
}

function validSchedule(address: string, input: Record<string, unknown>) {
  const { due_ms, interval_ms, instruction, id } = input;
  const count = Object.keys(input).length;
  switch (address) {
    case "@scheduler--list--schedules":
      return count === 0;
    case "@scheduler--get--schedule":
    case "@scheduler--cancel--schedule":
      return count === 1 && typeof id === "string" && id.length > 0 &&
        id.length <= 256;
    case "@scheduler--create--schedule":
      return count === (interval_ms === undefined ? 2 : 3) &&
        typeof instruction === "string" && instruction.trim().length > 0 &&
        instruction.length <= 4096 &&
        typeof due_ms === "number" && Number.isSafeInteger(due_ms) &&
        due_ms > 0 && due_ms <= 8.64e15 &&
        (interval_ms === undefined || (typeof interval_ms === "number" &&
          Number.isSafeInteger(interval_ms) && interval_ms > 0 &&
          interval_ms % 60000 === 0 && due_ms + interval_ms <= 8.64e15));
    default:
      return false;
  }
}

function actionRequest(room: number, row: unknown[], call: unknown) {
  const [, , address, input] = row;
  if (
    typeof address === "string" && address.startsWith("@scheduler--") &&
    !validSchedule(address, input as Record<string, unknown>)
  ) {
    return Promise.resolve([400, "invalid-input"]);
  }
  if (
    typeof address === "string" && address.startsWith("@notifications--") &&
    !validWatch(address, input as Record<string, unknown>)
  ) {
    return Promise.resolve([400, "invalid-input"]);
  }
  const details = typeof address === "string" &&
    /--(set--conversation_summary|read--conversation_intent|(?:add|edit|move|remove)--intent_bullet)$/
      .exec(address);
  if (details && !validDetails(details[1], input as Record<string, unknown>)) {
    return Promise.resolve([400, "invalid-input"]);
  }
  if (address === "@assistant--react--message") {
    const { operation, emoji } = input as Record<string, unknown>;
    if (
      !validReaction(operation, emoji) || typeof call !== "string" ||
      !call || call.length > 256
    ) {
      return Promise.resolve([400, "invalid-input"]);
    }
  }
  if (address === "@assistant--observe--resource") {
    const { score, reason = null } = input as Record<string, unknown>;
    if (!validObservation(score, reason)) {
      return Promise.resolve([400, "invalid-input"]);
    }
  }
  return new Promise<unknown[]>((resolve) => {
    pendingActions.set(room, resolve);
    emit(
      "action",
      room,
      address === "@assistant--react--message" ? [...row, call] : row,
    );
  });
}
async function respond(delivery: Delivery, retry = true): Promise<void> {
  const source = delivery[2];
  const timing = timings?.get(delivery[1] + ":" + source);
  const thread = delivery[1];
  const actor = delivery[12] ?? "assistant";
  const filesURL = Deno.env.get("TEAMWORKLOOP_SHARED_FILES_URL");
  if (filesURL && retry) {
    delivery[5] +=
      "\nRead INTENT.md for your role. If brief.md exists, treat it as project data. Do not send anything outside this graph. Link work products using Markdown with absolute browser URLs rooted at " +
      filesURL +
      " instead of local paths. Use draft.md for a requested initial draft.";
  }
  let server = servers.get(thread);
  try {
    if (server && server.actor !== actor) {
      servers.delete(thread);
      void stop(server.id);
      server = undefined;
    }
    if (!server) {
      if (servers.size >= maxConcurrentExecutions) {
        const idle = [...servers.entries()].find(([, v]) => !v.busy);
        if (idle) {
          servers.delete(idle[0]);
          void stop(idle[1].id);
        }
      }
      const home = codexHome;
      if (!home?.startsWith("/")) throw Error("Set TEAMWORKLOOP_CODEX_HOME");
      const args = ["codex", "app-server"];
      const workspace = Deno.env.get("TEAMWORKLOOP_CODEX_WORKSPACE");
      if (
        workspace &&
        (!workspace.startsWith("/") || !Deno.statSync(workspace).isDirectory)
      ) throw Error("Expected absolute workspace directory");
      if (!workspace && Deno.env.get("TEAMWORKLOOP_ISOLATED_HOST") !== "1") {
        args.push("--disable", "shell_tool", "--disable", "unified_exec");
      }
      const scratch = workspace || temp();
      const env: Record<string, string> = { CODEX_HOME: home };
      for (
        const key of [
          "PATH",
          "HOME",
          "TMPDIR",
          "LANG",
        ]
      ) {
        const value = Deno.env.get(key);
        if (value) env[key] = value;
      }
      const id = start(args, scratch, env, false);
      const worker = spareWorker ?? startWorker();
      spareWorker = undefined;
      children.get(worker)!.once("close", () => {
        void stop(id);
      });
      children.get(id)!.once("close", () => {
        void stop(worker);
        if (temps.delete(scratch)) {
          Deno.removeSync(scratch, { recursive: true });
        }
        // Leave a busy slot reachable by Stop until deliver settles.
        const current = servers.get(thread);
        if (current?.id === id && !current.busy) servers.delete(thread);
        readers.delete(id);
        children.delete(id);
      });
      server = {
        id,
        actor,
        busy: true,
        client: new WorkerTransport(
          scratch,
          Boolean(workspace),
          (line) => children.get(id)!.stdin.write(line + "\n"),
          () => read(id, 30 * 60 * 1000),
          (line) => children.get(worker)!.stdin.write(line + "\n"),
          () => read(worker, 30 * 60 * 1000),
          (hash) => attachments.read(hash),
          discover,
          uuidRefs?.graphRef ?? graphId,
          publicBase,
          uuidRefs,
        ),
      };
      servers.set(thread, server);
    }
    server.cancelled = undefined;
    server.busy = true;
    const answer = await server.client.deliver(
      delivery,
      (text, activity) => {
        if (timing && !activity && usableText(text)) {
          finishTiming(thread, source, "commentary");
        }
        emit("progress", thread, text, activity ?? null);
      },
      timing,
      actionRequest,
      coordination && actor === "assistant",
    );
    server.busy = false;
    if (!children.has(server.id)) servers.delete(thread);
    if (timing) {
      finishTiming(thread, source, usableText(answer) ? "reply" : "failed");
    }
    emit("result", thread, answer);
  } catch (error) {
    const failure = error instanceof DeliveryFailure
      ? error
      : new DeliveryFailure("unknown");
    if (server) await stop(server.id);
    servers.delete(thread);
    if (!server?.cancelled) {
      // Retry setup only. History or actions may otherwise be duplicated.
      if (retry && failure.retryable && source > 0) {
        return respond(delivery, false);
      }
      if (timing) finishTiming(thread, source, "failed");
      // First-commentary latency may already have been recorded.
      console.error(
        JSON.stringify({
          event: "delivery-failed",
          thread,
          source,
          reason: failure.code,
        }),
      );
    }
    emit("result", thread, [failure.code, failureMessages[failure.code]]);
  }
}
function projectRoom(ref: string, status: string) {
  return ["conversation", [1, "Shared conversation", 0, 0, status, 0, [
    "CHANNEL",
  ], ref], null];
}

// The local program supplies one RBel call. Each client adapter owns its external format.
// deno-lint-ignore no-explicit-any
async function call(op: string, ...[a, b, c, d, e, f]: any[]) {
  switch (op) {
    case "load-checkpoint": {
      const state = checkpoint(a, b);
      return state
        ? [
          state.id,
          state.through,
          state.protocol ?? "text",
          ...(state.reply === undefined ? [] : [state.reply]),
        ]
        : [];
    }
    case "save-checkpoint":
      commit(a, b, {
        id: c,
        through: d,
        protocol: e === "cwr" ? "cwr" : undefined,
        reply: f ?? undefined,
      });
      return;
    case "delivery-plan":
      return deliveryPlan(
        checkpoint(a, checkpointKey(b, d)),
        c,
        true,
        coordination && (d ?? "assistant") === "assistant",
      );
    case "defer":
      emit("result", a, "");
      return;
    case "interrupt": {
      const server = servers.get(a);
      if (server?.busy) {
        // A separate process owns each conversation. Bound a hung interrupt.
        const cancellation = server.cancelled = Symbol();
        const force = () => {
          if (
            servers.get(a) === server && server.busy &&
            server.cancelled === cancellation
          ) {
            void stop(server.id);
          }
        };
        try {
          if (server.client.interrupt()) setTimeout(force, 2000);
          else force();
        } catch {
          force();
        }
      }
      return;
    }
    case "execution-limit":
      return maxConcurrentExecutions;
    case "latency-enabled":
      return Boolean(timings);
    case "latency-accepted":
      timings?.set(a + ":" + b, new MentionTiming(a, b, c, d === true));
      return;
    case "latency-pickup": {
      const timing = timings?.get(a + ":" + b);
      if (timing) timing.pickupMs = timing.elapsed();
      return;
    }
    case "latency-stop":
      finishTiming(a, b, "stopped");
      return;
    case "coordinated":
    case "discovered": {
      const reply = discoveries.get(a);
      discoveries.delete(a);
      reply?.(
        op === "coordinated"
          ? coordinationPage(b)
          : uuidRefs
          ? b
          : bindPage(publicBase, b),
      );
      return;
    }
    case "action-result":
      pendingActions.get(a)?.(b ?? [403, "denied"]);
      pendingActions.delete(a);
      return;
    case "codex":
      checkAdmission("running");
      void respond(a);
      return;
    case "activity-note":
      return activityNote(a);
    case "arm":
      clearTimeout(scheduleTimer);
      if (a !== null) {
        // Check for wall-clock changes locally. Only a due deadline needs
        // a graph query and fresh snapshots for connected clients.
        const tick = () => {
          const remaining = a - Date.now();
          if (remaining <= 0) emit("scheduled", 0, "");
          else scheduleTimer = setTimeout(tick, Math.min(60_000, remaining));
        };
        scheduleTimer = setTimeout(
          tick,
          Math.min(60_000, Math.max(0, a - Date.now())),
        );
      }
      return;
    case "line-wait":
      return lineWaitMs ?? 0;
    case "query-timing":
      console.error(JSON.stringify({
        event: "graph_query",
        lineWaitMs: a === "history-page" ? (e ?? lineWaitMs) : undefined,
        operation: a,
        outcome: b,
        hostBuildSha: Deno.env.get("TEAMWORKLOOP_HOST_BUILD_SHA"),
        elapsedMs: Math.max(0, Date.now() - c),
        resultBytes: Array.isArray(d)
          ? new TextEncoder().encode(JSON.stringify(d)).length
          : typeof d === "string"
          ? new TextEncoder().encode(d).length
          : 0,
      }));
      return;
    case "now":
      return Date.now();
    case "attachment-store":
      attachments = new Attachments(a);
      return;
    case "file-response": {
      let content = null;
      try {
        if (d[c]) content = attachments.read(d[c][3]);
      } catch { /* unavailable */ }
      return await call("frame", a, ["file", b, content]);
    }
    case "valid-request-id":
      return validRequestId(a);
    case "account-members":
      return projects?.members() ?? null;
    case "project-status": {
      if (!projects) return;
      for (const [peer, session] of projects.peers) {
        if (session.n !== a[0] || !projects.active(session)) continue;
        const socket = sockets.get(peer);
        if (socket) {
          writeSocket(
            socket,
            JSON.stringify(projectRoom(session.conversation, a[4])) + "\n",
          );
        }
      }
      return;
    }
    case "project-login": {
      const socket = sockets.get(a);
      if (!socket || !projects || connections.get(a)?.rbel) return false;
      const session = projects.login(b, c === true);
      if (!session) return false;
      const { guest, conversation, n, id } = session;
      await call(
        "write",
        watched,
        storeCommand(["catalog-read", guest]),
        "catalog-read",
      );
      const [catalog, ...rooms] = readCall(await call("read", watched));
      const room = rooms.find((row) => Array.isArray(row) && row[0] === n);
      if (
        catalog !== "conversations" || !Array.isArray(room) ||
        typeof room[4] !== "string"
      ) return false;
      const request = storeCommand(["history", {
        member: guest,
        conversation: n,
      }]);
      await call("write", watched, request, "history");
      const [kind, ...rows] = readCall(await call("read", watched));
      if (kind !== "messages" || !projects.active(session)) return false;
      projects.peers.set(a, session);
      await call("authenticated", a, true);
      const send = (frame: unknown[]) =>
        writeSocket(socket, JSON.stringify(frame) + "\n");
      send([
        "desktop-v2",
        guest,
        [projects.owner, guest],
        false,
        null,
        null,
        null,
        null,
        null,
        ["capabilities-v1", "project-v1"],
        null,
        null,
        id,
      ]);
      if (c) send(["sync", "reset"]);
      send(projectRoom(conversation, room[4]));
      for (const row of rows) {
        if (!Array.isArray(row)) throw Error("Invalid project history");
        send(projects.message(session, row, null));
      }
      if (c) send(["cursor", crypto.randomUUID()]);
      send(["ready"]);
      await call("ready", a);
      return true;
    }
    case "project-broadcast": {
      if (!projects) return;
      for (const [peer, session] of projects.peers) {
        if (session.n !== b || !projects.active(session)) continue;
        const delivery = a.find(([name]: [string]) => name === session.guest);
        const socket = sockets.get(peer);
        if (!delivery || !socket) continue;
        const frame = projects.message(
          session,
          delivery[1],
          peer === c ? d : null,
        );
        writeSocket(
          socket,
          JSON.stringify(frame) + "\n" +
            (session.resume
              ? JSON.stringify(["cursor", crypto.randomUUID()]) + "\n"
              : ""),
        );
      }
      return;
    }
    case "graph-operation": {
      const conn = connections.get(a);
      if (projects && conn?.desktop && !conn.rbel) {
        const result = projects.request(b, c, d, e);
        for (const [peer, session] of projects.peers) {
          if (!projects.active(session)) sockets.get(peer)?.destroy();
        }
        return await call("frame", a, ["graph-server-v1", c, result]);
      }
      if (!graphChat || !conn?.desktop || conn.rbel) {
        return await call("frame", a, ["graph-server-v1", c, null]);
      }
      // Only RBel supplies the authenticated name. Never send the result
      // through the store, resume window or interpreter.
      void graphChat.request(b, c, d, e).catch(() => null).then((reply) => {
        if (connections.get(a) === conn && sockets.has(a)) {
          return call("frame", a, ["graph-server-v1", c, reply]);
        }
      }).catch(() => sockets.get(a)?.destroy());
      return;
    }
    case "customer-operator":
      return !connections.get(a)?.rbel && setupOperator(b);
    case "customer-operation": {
      // A slow graph launch must not block delivery chat or the next status read.
      const conn = connections.get(a);
      const socket = Deno.env.get("TEAMWORKLOOP_SETUP_SOCKET");
      if (!conn || !socket || !setupOperator(b)) return;
      void managerRequest(socket, d === "list" ? ["list"] : [d, e])
        .catch(() => ({ error: "unavailable" }))
        .then((reply) => {
          if (connections.get(a) === conn) {
            return call("frame", a, ["customers-v1", c, reply]);
          }
        })
        .catch(() => {
          sockets.get(a)?.destroy();
        });
      return;
    }
    case "desktop-v1-request": {
      // In v1 even "get-schedule" is message text. Receipts may include
      // printable Unicode, so the v2 ASCII restriction does not apply.
      let post;
      try {
        post = JSON.parse(a);
      } catch {
        return null;
      }
      if (
        !Array.isArray(post) || post.length !== 2 ||
        !printable(post[0]) || !printable(post[1])
      ) return null;
      return {
        operation: "send",
        receipt: post[0],
        text: post[1],
        conversation: 1,
        files: [],
      };
    }
    case "request": {
      // Only readRequest can supply a named request. Desktop input must
      // still pass the array checks below, even if it contains a JSON object.
      if (
        requestLine && typeof requestLine === "object" &&
        !Array.isArray(requestLine)
      ) {
        return messageRequest(requestLine, b);
      }
      let r;
      try {
        r = Array.isArray(requestLine)
          ? requestLine
          : JSON.parse(requestLine ?? a);
        if (
          Array.isArray(r) && r.length === 3 && r[0] === "typing" &&
          Number.isSafeInteger(r[1]) && r[1] > 0 && typeof r[2] === "boolean"
        ) {
          return {
            operation: "typing",
            conversation: r[1],
            state: r[2] ? "start" : "stop",
          };
        }
      } catch {
        return null;
      }
      if (
        !Array.isArray(r) || !validRequestId(r[0]) || typeof r[1] !== "string"
      ) return null;
      if (r[1] === "observations" && Array.isArray(r[2])) {
        const [room, message, version, score, reason] = r[2];
        const positive = (n: number) => Number.isSafeInteger(n) && n > 0;
        if (
          r.length !== 3 || !positive(room) || !positive(message) ||
          !(r[2].length === 2 || (r[2].length === 5 && positive(version) &&
            validObservation(score, reason)))
        ) return null;
        return {
          receipt: r[0],
          operation: "observations",
          conversation: room,
          observation: r[2].slice(1),
        };
      }
      if (b === "observer") return null;
      if (r[1] === "govern" && Array.isArray(r[2])) {
        const [conversation, from, to, checkpoint, reason] = r[2];
        if (
          r.length !== 3 || r[2].length !== 5 ||
          ![conversation, from, to, checkpoint].every((v) =>
            Number.isSafeInteger(v) && v >= 0
          ) ||
          !conversation || (!!from !== !!to) || typeof reason !== "string" ||
          (checkpoint
            ? (!to || !reason.trim() || reason.length > 500)
            : reason !== "")
        ) return null;
        return {
          operation: "govern",
          receipt: r[0],
          conversation,
          plan: [from, to, checkpoint, reason],
        };
      }
      if (r[1] === "conversation-intent" && Array.isArray(r[2])) {
        const [conversation, revision, bullets] = r[2];
        const edit = r[2].length === 3;
        if (
          r.length !== 3 || !Number.isSafeInteger(conversation) ||
          conversation < 1 ||
          !Number.isSafeInteger(revision) || revision < 0 ||
          (edit ? !validBullets(bullets) : r[2].length !== 2)
        ) return null;
        return {
          operation: r[1],
          receipt: r[0],
          conversation,
          revision,
          intent: edit ? ["save", ...bullets] : ["read"],
        };
      }
      if (r[1] === "conversation-metadata" && Array.isArray(r[2])) {
        const [conversation, summary, revision] = r[2];
        if (
          r.length !== 3 || !Number.isSafeInteger(conversation) ||
          conversation < 1 ||
          !(r[2].length === 1 ||
            (r[2].length === 3 && validSummary(summary) &&
              Number.isSafeInteger(revision) && revision >= 0))
        ) return null;
        return {
          operation: r[1],
          receipt: r[0],
          conversation,
          summary: summary ?? "",
          revision: revision ?? -1,
        };
      }
      if (r[1] === "graph-server-v1" && Array.isArray(r[2])) {
        if (
          r.length !== 3 || r[2].length !== 2 ||
          !r[2].every((v: unknown, index: number) =>
            (index === 1 && v === "Coworker Labs, PBC") ||
            (typeof v === "string" && /^[a-zA-Z0-9@._:/-]{0,100}$/.test(v))
          )
        ) return null;
        return {
          receipt: r[0],
          operation: r[1],
          action: r[2][0],
          value: r[2][1],
        };
      }
      if (r[1] === "customers-v1" && r.length === 3 && Array.isArray(r[2])) {
        const [action, value] = r[2];
        if (
          action === "list"
            ? r[2].length !== 1
            : (action !== "setup" && action !== "retry") ||
              r[2].length !== 2 || typeof value !== "string"
        ) return null;
        return {
          receipt: r[0],
          operation: "customers-v1",
          action,
          value: value ?? "",
        };
      }
      if (r[1] === "reactions" && Array.isArray(r[2])) {
        const [room, message, operation, emoji] = r[2];
        if (
          r.length !== 3 || !Number.isSafeInteger(room) || room < 1 ||
          !Number.isSafeInteger(message) || message < 1 ||
          !(r[2].length === 2 ||
            (r[2].length === 4 && validReaction(operation, emoji)))
        ) return null;
        return {
          receipt: r[0],
          operation: "reactions",
          conversation: room,
          reaction: r[2].slice(1),
        };
      }
      // A two-field lookup or a five-field one-shot has no overlap with
      // message frames. The authenticated connection supplies the owner.
      if (
        r.length === 2 && ["get-schedule", "cancel-schedule"].includes(r[1])
      ) {
        return {
          receipt: r[0],
          operation: r[1],
          conversation: 1,
          text: "",
          due: 0,
        };
      }
      if (
        r.length === 5 && r[1] === "schedule" && Number.isSafeInteger(r[2]) &&
        r[2] > 0 && Number.isSafeInteger(r[3]) && typeof r[4] === "string"
      ) {
        return {
          receipt: r[0],
          operation: r[1],
          conversation: r[2],
          text: r[4],
          due: r[3],
        };
      }
      // A numeric third argument is always a normal conversation command.
      if (
        typeof r[2] === "string" &&
        ["duplicate-coworker", "edit-coworker", "invite-coworker"].includes(
          r[1],
        )
      ) {
        const valid = r.length === 4 && /^[a-z][a-z0-9_-]{0,63}$/.test(r[2]) &&
          r[2] !== "nil";
        const payload = r[3];
        const ok = r[1] === "invite-coworker"
          ? Number.isSafeInteger(payload) && payload > 0
          : r[1] === "duplicate-coworker"
          ? typeof payload === "string" &&
            /^[a-zA-Z0-9_./-]{1,128}$/.test(payload)
          : payload && typeof payload === "object" && !Array.isArray(payload) &&
            Object.keys(payload).length > 0 &&
            Object.entries(payload).every(([field, value]) =>
              ["default", "instructions", "model"].includes(field) &&
              typeof value === "string" && value.trim().length > 0
            );
        return {
          receipt: r[0],
          operation: r[1],
          coworker: r[2],
          ...(valid && ok ? { payload } : {}),
        };
      }
      if (!Number.isSafeInteger(r[2]) || r[2] < 1) return null;
      if (r.length === 3 || r.length === 4) {
        try {
          // Closed admission still permits an exact receipt replay. Compute
          // the manifest without creating a table or inserting any bytes.
          const persist = b === "running" && !managed?.position;
          return {
            operation: "send",
            receipt: r[0],
            text: r[1],
            conversation: r[2],
            files: r.length === 3 ? [] : attachments.manifest(r[3], persist),
          };
        } catch {
          return null;
        }
      }
      if (
        r.length === 6 && r[3] === "file" && Number.isSafeInteger(r[4]) &&
        r[4] > 0 && Number.isSafeInteger(r[5]) && r[5] >= 0 && r[5] < 16
      ) {
        return {
          operation: "file",
          receipt: r[0],
          conversation: r[2],
          message: r[4],
          index: r[5],
        };
      }
      if (
        r.length !== 5 ||
        ![
          "create",
          "archive",
          "restore",
          "rename",
          "stop",
          "read-through",
          "create-channel",
        ]
          .includes(r[3]) ||
        !Number.isSafeInteger(r[4]) || r[4] < -1 ||
        !r[1].trim() || r[1].length > 100 || /[\p{C}\p{Zl}\p{Zp}]/u.test(r[1])
      ) return null;
      if (
        r[3] === "create-channel" &&
        (r[2] !== 1 || r[4] !== 0 || !/^#[a-z0-9]+(?:-[a-z0-9]+)*$/.test(r[1]))
      ) {
        return null;
      }
      if (r[3] === "read-through" || r[3] === "stop") {
        return messageRequest({
          receipt: r[0],
          operation: r[3],
          conversation: r[2],
          message: r[4],
        }, b);
      }
      // Desktop's default branch action is shared per source. Explicit
      // creations and older clients keep their independent request semantics.
      if (r[3] === "create" && r[4] > 0 && r[0].startsWith("branch:")) {
        r[3] = "ensure-branch";
      }
      return {
        receipt: r[0],
        operation: r[3],
        title: r[1],
        conversation: r[2],
        source: r[4],
      };
    }
    case "coordination":
      coordination = hosting && a === 1 && !args.includes("--no-coordination");
      return;
    case "args":
      return args;
    case "root":
      return here;

    case "env":
      return Deno.env.get(a) ?? "";
    case "print":
      console.log(a);
      return;
    case "warn":
      console.error(a);
      return;
    case "resolve":
      return resolve(a);
    case "temp":
      return temp();
    case "exists":
      try {
        Deno.statSync(a);
        return true;
      } catch (err) {
        if (err instanceof Deno.errors.NotFound) return false;
        throw err;
      }
    case "mkdir":
      Deno.mkdirSync(a, { recursive: true, mode: 0o700 });
      return;
    case "optional-lines":
      try {
        return Deno.readTextFileSync(a).split(/\r?\n/).map((line) =>
          line.trim()
        );
      } catch {
        return [];
      }
    case "file":
      return Deno.readTextFileSync(a);
    case "create":
      // Let Desktop open the private invitation directly. Never put it in the viewer.
      if (
        hosting && typeof a === "string" && a.endsWith(".invite") &&
        Deno.env.get("TEAMWORKLOOP_INVITE_HOST")
      ) {
        const index = args.indexOf("--port");
        const port = Number(args[index + 1]);
        if (index < 0 || !Number.isInteger(port) || port < 1 || port > 65535) {
          throw Error("Expected fixed room port");
        }
        b = JSON.stringify({
          ...JSON.parse(b),
          host: Deno.env.get("TEAMWORKLOOP_INVITE_HOST"),
          port,
        });
      }
      Deno.writeTextFileSync(a, b, { createNew: true, mode: c || 0o600 });
      return;
    case "rename":
      Deno.renameSync(a, b);
      return;
    case "lock": {
      const f = Deno.openSync(a, { create: true, append: true });
      if (!f.tryLockSync(true)) throw Error("Room already hosted");
      locks.push(f);
      if (hosting) {
        lockedRoom = resolve(args[1]);
        if (resolve(a) !== resolve(lockedRoom, "host.lock")) {
          throw Error("Wrong room lock");
        }
        existing?.checkIdentity();
      }
      return;
    }
    case "random":
      return crypto.getRandomValues(new Uint8Array(a)).toHex();
    case "mention":
      return /^\s*@([a-z][a-z0-9_-]{0,63})(?:\s|$)/u.exec(a)?.[1] ?? "";
    case "subscribe":
      if (sockets.has(a)) subscribed.add(a);
      return;
    case "progress":
      if (subscribed.has(a)) {
        await call(
          "frame",
          a,
          [
            "progress",
            b,
            c,
            d,
            ...(Array.isArray(e) && e.length ? [e] : []),
          ],
        );
      }
      return;
    case "printable":
      return printable(a);
    case "join":
      return a.join("");
    case "limit":
      return (c === "utf16" ? a.length : [...a].length) <= b;
    case "prefix":
      return [...a].slice(0, b).join("");
    case "spaces":
      return a.trim().replace(/\s+/gu, " ");
    case "trim":
      return a.trim();
    case "replace":
      return a.replaceAll(b, c);
    case "rejected":
    case "authenticated":
    case "ready": {
      const state = connections.get(a);
      if (!state) return;
      const now = performance.now();
      if (op === "authenticated") {
        state.desktop = b;
        if (state.metrics.dispatched) {
          state.metrics.authMs = Math.round(now - state.metrics.dispatched);
        }
      }
      const historyMs = op === "ready"
        ? Math.round(now - state.since)
        : undefined;
      if (state.desktop && historyMs !== undefined && state.metrics.offered) {
        state.metrics.ready = state.metrics.snapshot(
          historyMs,
          Deno.env.get("TEAMWORKLOOP_HOST_BUILD_SHA"),
        );
      }
      state.stage = op === "authenticated" ? "history" : op;
      state.since = now;
      if (sockets.has(a)) diagnostic(a, op, undefined, historyMs);
      return;
    }
    case "listen": {
      checkAdmission(e);
      const cert = Deno.readTextFileSync(c);
      // Match remote.ts for rooms without a configured public name.
      graphId = publicBase ?? new Uint8Array(
        await crypto.subtle.digest("SHA-256", new TextEncoder().encode(cert)),
      ).toHex();
      const server = createServer({
        cert,
        key: Deno.readTextFileSync(d),
        handshakeTimeout: 10000,
      }, (s) => {
        const id = lines(s, true);
        const state = {
          stage: "invitation" as Stage,
          since: performance.now(),
          metrics: new ConnectionMetrics(),
        };
        connections.set(id, state);
        s.once("timeout", () => diagnostic(id, "invitation_timeout"));
        s.once("error", () => diagnostic(id, "socket_error", state.stage));
        s.once("close", () => {
          diagnostic(id, "disconnected", state.stage);
        });
      });
      server.on("tlsClientError", (error: NodeJS.ErrnoException, socket) => {
        diagnostic(
          socketId(socket),
          // Deno 2.9 can omit the Node error code.
          error.code === "ERR_TLS_HANDSHAKE_TIMEOUT" ||
            error.message === "TLS handshake timeout"
            ? "tls_timeout"
            : "tls_failed",
        );
      });
      await new Promise<void>((ok, fail) => {
        server.once("error", fail);
        server.listen(Number(b), a, ok);
      });
      const addr = server.address();
      if (!addr || typeof addr === "string") throw Error("No port");
      projects?.listen(a, addr.port, cert);
      graphChat?.listen(a, addr.port, lockedRoom!);
      return String(addr.port);
    }
    case "connect": {
      const s = await dialRoom(a, async (host) => {
        const socket = connect({ host, port: Number(b), ca: c, servername: d });
        await new Promise<void>((ok, fail) => {
          socket.once("error", fail);
          socket.once("secureConnect", ok);
        });
        return socket;
      });
      return lines(s, e === true);
    }
    case "terminalText":
      if (!a.startsWith("\x1e")) return a;
      try {
        const text = JSON.parse(a.slice(1));
        return typeof text === "string" ? text : "";
      } catch {
        return "";
      }
    case "stdin": {
      let paste: string[] | undefined;
      createInterface({ input: process.stdin }).on(
        "line",
        (x) => {
          if (!paste && x === "/paste") paste = [];
          else if (!paste) emit("input", 0, x);
          else if (x === "/send") {
            emit("input", 0, paste.join("\n"));
            paste = undefined;
          } else if (x === "/cancel") paste = undefined;
          else paste.push(x);
        },
      ).on("close", () => emit("eof", 0));
      return;
    }
    case "event": {
      // nextEvent can read store pages independently of the previous line.
      lineWaitMs = undefined;
      const row = await nextEvent(a === "poll");
      const arrival = arrivals.get(row);
      lineWaitMs = arrival === undefined
        ? undefined
        : Math.round(performance.now() - arrival);
      // The interpreter dispatches one event at a time. Keep large
      // messages on this side of the pipe until it requests the parsed row.
      requestLine = undefined;
      // Earlier lines still need their negotiated format after the socket closes.
      if (row[0] === "closed") {
        projects?.peers.delete(Number(row[1]));
        connections.delete(Number(row[1]));
      }
      if (row[0] === "line") {
        const peer = Number(row[1]);
        sockets.get(peer)?.emit("consumed");
        const state = connections.get(peer);
        if (state?.firstLine === "queued") {
          state.firstLine = "dispatched";
          state.metrics.queueMs = lineWaitMs ?? 0;
          state.metrics.dispatched = performance.now();
        }
        const line = row[2];
        if (
          state?.metrics.offered && typeof line === "string" &&
          line.startsWith("desktop-interactive-v1 ")
        ) {
          const report = state.metrics.report(line);
          if (report) console.error(JSON.stringify(report));
          return ["ignored", peer];
        }
        // Project sockets never join the room client list or command parser.
        const session = projects?.peers.get(peer);
        if (projects && session) {
          let input;
          try {
            input = JSON.parse(String(line));
          } catch { /* reject */ }
          if (
            projects.active(session) && Array.isArray(input) &&
            input.length === 3 &&
            validRequestId(input[0]) && typeof input[1] === "string" &&
            input[2] === 1
          ) {
            return ["project-post", peer, [
              session.guest,
              session.n,
              input[0],
              input[1],
            ]];
          }
          sockets.get(peer)?.destroy();
          return ["ignored", peer];
        }
        if (
          state?.stage === "invitation" && typeof line === "string" &&
          line.startsWith("cwr-rbel-v1 ")
        ) {
          state.rbel = true;
          row[2] = "desktop-v2 " + line.slice("cwr-rbel-v1 ".length);
        } else if (
          state?.stage === "invitation" && typeof line === "string" &&
          line.startsWith("terminal-rbel-v1 ")
        ) {
          state.terminal = true;
          row[2] = line.slice("terminal-rbel-v1 ".length);
          if (!/^[a-f0-9]+$/.test(String(row[2]))) row[2] = "";
        } else if (state?.terminal && typeof line === "string") {
          try {
            const text = readData(line);
            if (typeof text !== "string" || text.startsWith("\x1e")) {
              throw Error("Invalid terminal message");
            }
            row[2] = text;
          } catch {
            sockets.get(peer)?.destroy();
            return ["ignored", peer];
          }
        } else if (state?.rbel && state.desktop && typeof line === "string") {
          try {
            const command = readRequest(line);
            if (typeof command === "string") row[2] = command;
            else {
              requestLine = command;
              row[2] = "[]";
            }
          } catch {
            await call("frame", peer, ["conflict", null, "invalid-request"]);
            return ["ignored", peer];
          }
        } else if (
          state?.desktop && typeof line === "string" && line.startsWith("[")
        ) {
          requestLine = line;
          row[2] = "[]";
        }
      }
      return row;
    }
    case "start":
    case "start-shared": {
      if (
        hosting &&
        (!checkedStore || a[1] !== "--project" || a[3] !== checkedStore)
      ) {
        throw Error("Missing recovery handshake before store startup");
      }
      const pool = hosting && op === "start-shared" &&
        Deno.env.get("TEAMWORKLOOP_PROCESS_READS") !== "0";
      const overlap = pool && hasLogHeader(a[3]);
      const store = start(a, b || Deno.cwd(), Object.fromEntries(c || []));
      if (overlap) warmPool(store);
      else if (pool) deferredPool = store;
      return store;
    }
    case "wait": {
      const p = children.get(a)!;
      if (p.exitCode !== null) return p.exitCode;
      if (p.signalCode !== null) return 1;
      const timer = setTimeout(() => p.kill("SIGKILL"), 10000);
      try {
        return await new Promise<number>((ok) =>
          p.once("exit", (code) => ok(code ?? 1))
        );
      } finally {
        clearTimeout(timer);
      }
    }
    case "recovery": {
      if (
        !lockedRoom || lockedRoom !== resolve(a) ||
        resolve(b, "..") !== lockedRoom || checkedStore
      ) {
        throw Error("Expected one recovery check under the room lock");
      }
      existing?.checkStore(b);
      managed = recovery(a, b, managedStart);
      publicBase = graphBase(
        lockedRoom,
        Deno.env.get("TEAMWORKLOOP_GRAPH_BASE"),
      );
      if (Deno.env.get("TEAMWORKLOOP_UUID_REFS") !== "0") {
        uuidRefs = UuidRefs.host(lockedRoom, b, publicBase);
        uuidRefs.localAlias = Deno.env.get("TEAMWORKLOOP_GRAPH_ALIAS");
        const names = Deno.env.get("TEAMWORKLOOP_GRAPH_NAMES");
        if (names !== undefined) {
          uuidRefs.configureNames(JSON.parse(Deno.readTextFileSync(names)));
        }
      }
      const owner = Deno.env.get("TEAMWORKLOOP_ACCOUNT");
      if (owner) {
        if (
          !uuidRefs || graphDirectory || lockedRoom !== resolve(owner, "room")
        ) throw Error("Invalid personal host");
        projects = new Projects(owner, uuidRefs);
      }
      if (graphDirectory) {
        if (!uuidRefs) throw Error("Graph Server requires UUID refs");
        const { GraphChat } = await import(
          "../../areas/cwr/graph-server/chat.ts"
        );
        graphChat = new GraphChat(
          graphDirectory,
          Number(Deno.env.get("TEAMWORKLOOP_GRAPH_SERVER_PORT")),
          uuidRefs.graphRef,
        );
        await graphChat.restore();
      }
      checkedStore = b;
      return managed?.position ?? 0;
    }
    case "probe":
      return managed?.probe(a);
    case "transition": {
      const decision = reportStatus!.transition(a, b, c, d);
      if (decision === "exit") {
        await reportStatus!.acknowledgeExit(a);
        await closeGraphs();
        cleanup();
        Deno.exit();
      }
      return decision ?? "rejected";
    }
    case "listenStatus":
      reportStatus = serveStatus(
        a,
        (id, action) => emit("operator", id, action),
        () => pendingWrites,
        b === true,
        maxConcurrentExecutions,
        managed,
        () => snapshotStartup,
      );
      return;
    case "status":
      reportStatus!.report(a, b, c, d);
      return;
    case "watch":
      watched = a;
      if (children.get(a)?.exitCode !== null) emit("exit", a);
      else if (hosting && Deno.env.get("TEAMWORKLOOP_SNAPSHOT_READS") === "1") {
        if (!/^[1-4]$/.test(readerCount)) {
          throw Error("Expected 1-4 snapshot readers");
        }
        for (let i = 0; i < Number(readerCount); ++i) void warmReader(a);
      }
      if (deferredPool === a) {
        deferredPool = undefined;
        warmPool(a);
      }
      return;
    case "hold-input": {
      const state = connections.get(a);
      if (state) state.opening = [];
      return;
    }
    case "release-input": {
      const state = connections.get(a);
      if (state?.opening) {
        queue = state.opening.concat(queue);
        delete state.opening;
      }
      return;
    }
    case "resume-login": {
      const match = /^resume-v1 (\S{1,128}) (\S{1,128})$/.exec(a);
      return match ? ["desktop-v2 " + match[1], match[2]] : null;
    }
    case "resume-plan": {
      const socket = sockets.get(a);
      const connection = connections.get(a);
      if (!socket || !connection) return false;
      const window = windows.get(b) ?? new ReplayWindow();
      windows.set(b, window);
      // A reserved reset cursor. Older servers already respond with a full reset.
      const recent = /^recent-v1-(0|[1-9][0-9]{0,7})$/.exec(c);
      if (recent) connection.recent = Number(recent[1]);
      else if (c !== "full-v1") connection.recent = 0;
      // A v2 reset pages the catalog. Continuations select one authorized
      // room, with one overlapping row at a member-visible offset.
      const multi = /^recent-v2-(0|[1-9][0-9]{0,15})-(0|[1-9][0-9]{0,7})$/.exec(
        c,
      );
      if (
        multi && Number.isSafeInteger(Number(multi[1])) &&
        (multi[1] === "0") === (multi[2] === "0")
      ) {
        connection.recentRoom = Number(multi[1]);
        connection.recent = Number(multi[2]);
      }
      const lines = window.since(c);
      writeSocket(
        socket,
        JSON.stringify(["sync", lines ? "delta" : "reset"]) + "\n",
      );
      if (lines) {
        connection.replay = lines;
        connection.metrics.replayMode = "delta";
        connection.metrics.messagesReplayed = lines.length;
      }
      return lines !== null;
    }
    case "resume-finish": {
      const socket = sockets.get(a);
      const connection = connections.get(a);
      if (!socket || !connection) return;
      for (const line of connection.replay ?? []) writeSocket(socket, line);
      delete connection.replay;
      mark(a, windows.get(b)!);
      connection.following = b;
      return;
    }
    case "resume-post":
      for (const [member, row] of a) {
        const window = windows.get(member);
        if (!window) continue;
        window.append(messageLine(b, row));
        for (const [peer, connection] of connections) {
          if (connection.following === member) mark(peer, window);
        }
      }
      return;
    case "desktop-history": {
      if (a !== watched || !children.has(a)) throw Error("Expected store");
      const request = storeCommand(["history", { member: c, conversation: d }]);
      await call("write", a, request, "history");
      const reply = await call("read", a);
      if (!reply) throw Error("History unavailable");
      const [kind, ...rows] = readCall(reply);
      if (kind !== "messages") throw Error("Invalid history");
      const socket = sockets.get(b);
      if (socket) await desktopHistory(socket, d, rows);
      return;
    }
    case "serial-reactions":
    case "serial-attention": {
      const connection = connections.get(a);
      const socket = sockets.get(a);
      const reactions = op === "serial-reactions";
      if (!connection || !socket) return false;
      if (reactions) {
        // Reserve the last reader for the more expensive attention scan.
        if (
          connection.following !== b || connection.rbel ||
          availableReaders.length < 2
        ) return true;
      } else {
        if (connection.following !== b || connection.attention) return false;
        connection.attention = true;
      }
      const [id] = await pinReaders(1);
      if (id === undefined) return true;
      const operation = reactions ? "reaction-history" : "history-attention";
      const live = reactions ? new Set<string>() : undefined;
      if (live) connection.liveReactions = live;
      void (async () => {
        try {
          await call("write", id, storeCommand([operation, b]));
          const [kind, ...rows] = readCall(await read(id) ?? "");
          if (kind !== operation) throw Error("Invalid subscription snapshot");
          for (const row of rows) {
            if (socket.destroyed) break;
            if (live) {
              // A newer full state (including a removal) always wins.
              for (const frame of row as unknown[][]) {
                if (!live.has(JSON.stringify([frame[1], frame[2]]))) {
                  writeSocket(socket, JSON.stringify(frame) + "\n");
                }
              }
            } else {
              writeSocket(socket, JSON.stringify([kind, row]) + "\n");
            }
          }
          if (children.get(id)?.exitCode === null) availableReaders.push(id);
        } catch {
          await stop(id);
          socket.destroy();
        } finally {
          if (live) delete connection.liveReactions;
        }
      })();
      return false;
    }
    case "queue-history": {
      if (a !== watched || !children.has(a)) throw Error("Expected store");
      const connection = connections.get(b);
      if (connection) {
        const target = connection.recentRoom;
        const visible: number[] = d.flatMap(([rooms]: HistoryTask) => rooms);
        if (target && !visible.includes(target)) {
          sockets.get(b)?.destroy();
          return;
        }
        connection.metrics.replayMode = target
          ? "page"
          : target === 0
          ? "recent"
          : connection.recent === undefined || visible.length > 1
          ? "full"
          : connection.metrics.roomsCount > 1
          ? "lazy"
          : "recent";
        const selected = target ? [target] : visible;
        const tasks: HistoryTask[] = target === undefined
          ? d
          : selected.map((room) => [[room], 0]);
        connection.history = {
          member: c,
          rooms: new Set(selected),
          tasks,
          recent: target !== undefined || visible.length === 1
            ? connection.recent
            : undefined,
          resume: e,
          lines: [],
        };
        const reader = await pinReaders(tasks.length);
        if (!reader.length) emit("history-page", b);
        else {
          connection.history.deferred = [];
          void replaySnapshot(reader, b, connection.history);
        }
      }
      return;
    }
    case "read": {
      if (a !== watched) return await read(a, b);
      try {
        const reply = await read(a, b);
        if (reply !== null) pendingWrites = 0;
        return reply;
      } finally {
        clearTimeout(storeTimer);
        if (storeStart !== undefined) {
          const storeMs = Math.round(performance.now() - storeStart);
          storeStart = undefined;
          if (storeMs >= 500 || storeKind === "send" || storeKind === "ask") {
            console.error(JSON.stringify({
              time: new Date().toISOString(),
              event: "store_timing",
              operation: storeKind,
              lineWaitMs,
              storeMs,
            }));
          }
        }
        storeTimer = undefined;
      }
    }
    case "frames": {
      // Keep all protocol conversion, metrics and write limits in one place.
      const socket = sockets.get(a);
      if (!socket || socket.destroyed) return;
      socket.cork();
      try {
        for (const frame of b) {
          if (socket.destroyed) break;
          await call("frame", a, c === undefined ? frame : [c, ...frame]);
        }
      } finally {
        socket.uncork();
      }
      return;
    }
    case "frame": {
      const connection = connections.get(a);
      const session = projects?.peers.get(a);
      if (session) {
        // Only send receipts reach this path. Never expose the source key.
        if (b[0] === "replay") {
          const key = session.messages.get(b[2][2]);
          b = key
            ? ["replay", b[1], ["launch", "message", key]]
            : ["conflict", b[1]];
        } else if (b[0] !== "conflict") return;
      }
      // Terminal messages can start with an author named like an event.
      if (connection?.desktop) {
        if (b[0] === "reaction-state" && connection.liveReactions) {
          connection.liveReactions.add(JSON.stringify([b[1], b[2]]));
        }
        // Pending conversations still include new posts in their next
        // store reads. Completed and newly created rooms use live delivery.
        if (b[0] === "message" && connection.history?.rooms.has(b[6])) {
          // Serial pages will include new posts. A pinned reader cannot,
          // so deliver their authorized frames before ready and the cursor.
          const held = connection.history.deferred;
          if (held) {
            const size = (connection.history.deferredSize ?? 0) +
              JSON.stringify(b).length;
            connection.history.deferredSize = size;
            if (held.length >= 128 || size > 8 * 1024 * 1024) {
              sockets.get(a)?.destroy();
            } else held.push(b);
          }
          return;
        }
        if (b[0] === "coworkers") {
          b[1] = b[1].map(([ref, actions]: [string, string[]]) => ({
            actions,
            ref,
          }));
        }
        if (b[0] === "coworker-created" || b[0] === "coworker-edited") {
          b[2] = { ref: b[2] };
        }
      }
      // Only extend the authenticated JSON greeting. The named RBel v1
      // protocol rejects unknown fields and the recovery greeting is shorter.
      if (
        publicBase && !connection?.rbel && b[0] === "desktop-v2" &&
        b.length === 11 && b[10] === "typing-v1"
      ) b = [...b, publicBase];
      if (connection?.desktop && !connection.rbel) {
        if (
          (projects || graphChat) && b[0] === "desktop-v2" &&
          Array.isArray(b[9])
        ) {
          b[9].push("graph-server-v1");
        }
        const metrics = connection.metrics;
        if (b[0] === "desktop-v2" && Array.isArray(b[9]) && !session) {
          metrics.offered = true;
          metrics.catalogMs = Math.round(performance.now() - connection.since);
          b[9].push("desktop-interactive-v1");
        }
        if (connection.stage === "history" && b[0] === "conversation") {
          metrics.roomsCount++;
        }
        desktopRefs(b);
      }
      return await call(
        "write",
        a,
        connection?.rbel
          ? printEvent(b)
          : connection?.terminal
          ? printData(b)
          : JSON.stringify(b),
      );
    }
    case "write": {
      const p = children.get(a);
      if (p && a === watched && !readOnly.has(c)) {
        if (managed?.position) throw Error("Write refused during recovery");
        pendingWrites++;
      }
      if (p?.pid && a === watched) {
        storeStart = performance.now();
        storeKind = c;
        storeTimer = watchStore(c, p.pid);
      }
      if (p) p.stdin.write(b + "\n");
      else {
        const s = sockets.get(a);
        if (s) {
          const line = b.includes("\n") || b.includes("\r")
            ? "\x1e" + JSON.stringify(b)
            : b;
          writeSocket(s, line + "\n");
        }
      }
      return;
    }
    case "stop":
      return await stop(a);
    case "run": {
      const result = await new Deno.Command(a[0], {
        args: a.slice(1),
        cwd: b || Deno.cwd(),
        stdout: "piped",
        stderr: "piped",
        stdin: "null",
        signal: AbortSignal.timeout(180000),
      }).output();
      return [
        result.code,
        new TextDecoder().decode(result.stdout),
        new TextDecoder().decode(result.stderr),
      ];
    }
    case "backup": {
      const db = new DatabaseSync(a);
      try {
        await backup(db, b);
        return;
      } finally {
        db.close();
      }
    }
    case "sql": {
      const db = new DatabaseSync(a);
      try {
        return db.prepare(b).all(...(c ?? []));
      } finally {
        db.close();
      }
    }
    default:
      throw Error("Unknown operation " + op);
  }
}
try {
  prepareWorker();
  for await (const line of createInterface({ input: app.stdout })) {
    const [op, ...params] = readCall(line);
    const value = await call(op, ...params);
    app.stdin.write(printValue(value ?? null) + "\n");
  }
  Deno.exitCode = app.exitCode ??
    await new Promise<number>((ok) =>
      app.once("exit", (code) => ok(code ?? 1))
    );
} finally {
  await closeGraphs();
  cleanup();
}
Deno.exit(Deno.exitCode);
