import { strict as assert } from "node:assert";
import { TextLineStream } from "jsr:@std/streams@1/text-line-stream";
import { startTestRoom } from "./test_room.ts";
import { ReplayWindow } from "./resume.ts";

const ring = new ReplayWindow();
const stale = ring.cursor;
for (let i = 0; i < 257; i++) ring.append(String(i));
assert.equal(ring.since(stale), null);
const prior = ring.cursor;
ring.append("x".repeat(1024 * 1024 + 1));
assert.equal(ring.since(prior), null);
assert.deepEqual(ring.since(ring.cursor), []);

const root = Deno.makeTempDirSync();
const encode = (s: string) => new TextEncoder().encode(s);
const ticket = (name: string) =>
  JSON.parse(Deno.readTextFileSync(root + "/room/" + name + ".invite"));
async function dial(
  port: number,
  name: string,
  cursor?: string,
  override?: string,
) {
  const { cert, token } = ticket(name);
  const start = performance.now();
  const socket = await Deno.startTls(
    await Deno.connect({ hostname: "127.0.0.1", port }),
    { hostname: "launch.local", caCerts: [cert] },
  );
  const reader = socket.readable.pipeThrough(new TextDecoderStream())
    .pipeThrough(new TextLineStream()).getReader();
  const send = async (line: string) => {
    let data = encode(line + "\n");
    while (data.length) data = data.subarray(await socket.write(data));
  };
  await send(
    cursor
      ? "resume-v1 " + (override ?? token) + " " + cursor
      : "desktop-v2 " + token,
  );
  let bytes = 0, messages = 0;
  async function next() {
    const { value } = await reader.read();
    if (value === undefined) throw Error("closed");
    bytes += encode(value + "\n").length;
    const frame = JSON.parse(value);
    if (frame[0] === "message") messages++;
    return frame;
  }
  return {
    next,
    send,
    close: () => socket.close(),
    stats: () => ({
      ms: Math.round(performance.now() - start),
      bytes,
      messages,
    }),
  };
}

type Snapshot = {
  messages: Map<string, unknown>;
  catalog: Map<number, unknown>;
  reads: Map<number, number>;
  cursor: string;
  before?: number;
  index?: unknown[];
  boundaries: Map<number, number>;
};
function apply(state: Snapshot, frame: unknown[]) {
  const [kind, id, value] = frame;
  if (kind === "message") state.messages.set(JSON.stringify(id), frame);
  if (kind === "conversation") state.catalog.set((id as number[])[0], id);
  if (kind === "read-position") state.reads.set(id as number, value as number);
  if (kind === "history-index") (state.index ??= []).push(id);
  if (kind === "history-before") {
    state.before = value as number;
    state.boundaries.set(id as number, value as number);
  }
  if (kind === "cursor") state.cursor = id as string;
}
async function join(
  port: number,
  cursor?: string,
  previous?: Snapshot,
  name = "randall",
) {
  const client = await dial(port, name, cursor);
  assert.equal((await client.next())[1], name);
  await client.send("subscribe-reads\nsubscribe-stop\nsubscribe-progress");
  const mode = cursor ? (await client.next())[1] : "legacy";
  const state: Snapshot = {
    messages: new Map(mode === "delta" ? previous?.messages : []),
    catalog: new Map(),
    reads: new Map(),
    cursor: "",
    boundaries: new Map(),
  };
  while (true) {
    const frame = await client.next();
    if (frame[0] === "stops-ready") break;
    apply(state, frame);
  }
  if (cursor) assert(state.cursor);
  return { client, state, mode, stats: client.stats() };
}
function compare(a: Snapshot, b: Snapshot) {
  assert.deepEqual(a.messages, b.messages);
  assert.deepEqual(a.catalog, b.catalog);
  assert.deepEqual(a.reads, b.reads);
}
const timeout = setTimeout(() => {
  throw Error("resume timeout");
}, 900000);
try {
  const room = await startTestRoom(root);
  const { port, a, b } = room;
  let saved = "";
  try {
    const initial = await join(port, "-");
    assert.equal(initial.mode, "reset");
    const state = initial.state;
    const channel = b.conversations[0];
    for (let i = 0; i < 100; i++) {
      await channel.sendMessage("live " + i);
      let frame;
      do {
        frame = await initial.client.next();
        apply(state, frame);
      } while (frame[0] !== "cursor");
    }
    assert.equal(state.messages.size, 100);
    initial.client.close();
    const fast = await join(port, state.cursor, state);
    assert.equal(fast.mode, "delta");
    assert.equal(fast.stats.messages, 0);
    fast.client.close();
    const full = await join(port);
    compare(fast.state, full.state);
    full.client.close();
    for (const [end, start] of [[0, 68], [69, 37], [7, 0]]) {
      const recent = await join(port, "recent-v1-" + end);
      assert.equal(recent.state.before, start);
      assert.deepEqual(
        [...recent.state.messages],
        [...full.state.messages].slice(start, end || 100),
      );
      recent.client.close();
    }
    console.log({ unchanged: { full: full.stats, resume: fast.stats } });
    const first = await channel.sendMessage("while away");
    await a.conversations[0].readThrough!(first.messageRef[2]);
    const thread = await b.createConversation(
      "Draft",
      channel.ref[2],
      first.messageRef[2],
    );
    await thread.rename("Final");
    const interrupted = await dial(port, "randall", state.cursor);
    assert.equal((await interrupted.next())[1], "randall");
    const during = thread.sendMessage("during catch-up");
    assert.equal((await interrupted.next())[1], "delta");
    while ((await interrupted.next())[0] !== "message") {
      /* consume catalog */
    }
    interrupted.close(); // discard staging before the cursor
    await during;
    const retry = await join(port, state.cursor, state);
    assert.equal(retry.mode, "delta");
    assert.equal(retry.stats.messages, 2);
    assert.equal(retry.state.messages.size, 102);
    saved = retry.state.cursor;
    const unchanged = await join(port, saved, retry.state);
    assert.equal(unchanged.mode, "delta");
    assert.equal(unchanged.stats.messages, 0);
    assert.deepEqual([...unchanged.state.catalog], [...retry.state.catalog]);
    unchanged.client.close();
    const reference = await join(port);
    compare(retry.state, reference.state);
    const lazy = await join(port, "-");
    assert.equal(lazy.state.before, 69);
    assert.deepEqual(
      [...lazy.state.messages],
      [...reference.state.messages].slice(69, 101),
    );
    assert.deepEqual(
      lazy.state.index?.map((row) => (row as number[]).slice(0, 2)),
      [[1, 101], [thread.ref[2], 1]],
    );
    await lazy.client.send("subscribe-attention");
    for (const n of [1, thread.ref[2]]) {
      const [kind, [room, owned, alerts]] = await lazy.client.next();
      assert.equal(kind, "history-attention");
      assert.equal(room, n);
      assert(Array.isArray(owned) && Array.isArray(alerts));
    }
    lazy.client.close();
    const page = await join(port, "recent-v2-" + thread.ref[2] + "-1");
    assert.deepEqual(
      [...page.state.messages],
      [...reference.state.messages].slice(101),
    );
    page.client.close();
    const multi = await join(port, "full-v1");
    assert.equal(multi.state.before, undefined);
    compare(multi.state, reference.state);
    multi.client.close();
    const bounded = await join(port, "recent-v2-0-0");
    assert.equal(bounded.state.boundaries.get(1), 69);
    assert.equal(bounded.state.boundaries.get(thread.ref[2]), 0);
    assert.equal(bounded.state.messages.size, 33);
    bounded.client.close();
    const earlier = await join(port, "recent-v2-1-70");
    assert.deepEqual([...earlier.state.boundaries], [[1, 38]]);
    assert.deepEqual(
      [...earlier.state.messages],
      [...full.state.messages].slice(38, 70),
    );
    earlier.client.close();
    const invisible = await dial(port, "randall", "recent-v2-999999-1");
    await assert.rejects(async () => {
      while (true) assert.notEqual((await invisible.next())[0], "message");
    }, /closed|reset/i);
    console.log({ twoMissed: { full: reference.stats, resume: retry.stats } });
    reference.client.close();
    await retry.client.send(JSON.stringify(["proof", "back online", 1]));
    let posted;
    do {
      posted = await retry.client.next();
    } while (posted[0] !== "message");
    assert.equal(posted[5], "proof");
    retry.client.close();
    const wrong = await join(port, saved, undefined, "dan");
    assert.equal(wrong.mode, "reset");
    assert.equal(wrong.stats.messages, 32);
    wrong.client.close();
    const denied = await dial(port, "randall", saved, "invalid");
    await assert.rejects(denied.next(), /closed/);
  } finally {
    await room.close();
  }
  const old = ticket("randall");
  Deno.writeTextFileSync(
    root + "/room/randall.invite",
    JSON.stringify({ ...old, token: crypto.randomUUID() }),
  );
  const replies = Array.from({ length: 65 }, (_, i) => "reply " + i);
  const restarted = await startTestRoom(root);
  try {
    const revoked = await dial(restarted.port, "randall", saved, old.token);
    await assert.rejects(revoked.next(), /closed/);
    const reset = await join(restarted.port, saved);
    assert.equal(reset.mode, "reset");
    assert.equal(reset.stats.messages, 32);
    reset.client.close();

    // Abandon a partial reset. No cursor was committed, so a fresh reader
    // must still receive every message from the start.
    const abandoned = await dial(restarted.port, "randall", "-");
    while ((await abandoned.next())[0] !== "message") {
      /* wait for the first page */
    }
    abandoned.close();

    // Keep the thread replaying after the main conversation goes live.
    const main = restarted.b.conversations[0];
    const thread = restarted.b.conversations.find((c) => c.title === "Final");
    assert(thread);
    for (const text of replies) await thread.sendMessage(text);

    // A send after the first page must reach the reader before the reset
    // cursor. Counting frames also catches duplicates hidden by the map.
    const reader = await dial(restarted.port, "randall", "full-v1");
    const received: string[] = [];
    let cursor = "";
    for (;;) {
      const frame = await reader.next();
      if (frame[0] === "ready") break;
      if (frame[0] === "cursor") cursor = frame[1];
      if (frame[0] !== "message") continue;
      assert(!cursor, "message after the reset cursor");
      received.push(frame[3]);
      if (received.length === 1) {
        await main.sendMessage("while replaying");
      } else if (frame[3] === "during catch-up") {
        await main.sendMessage("already live");
      }
    }
    assert(cursor);
    assert.equal(received.filter((s) => s === "while replaying").length, 1);
    assert.equal(received.filter((s) => s === "already live").length, 1);
    assert.deepEqual(received.filter((s) => s.startsWith("reply ")), replies);
    assert.equal(received.length, 105 + replies.length);
    assert.deepEqual(
      received.slice(0, 100),
      Array.from({ length: 100 }, (_, i) => "live " + i),
    );
    reader.close();
    const caughtUp = await join(restarted.port, cursor);
    assert.equal(caughtUp.mode, "delta");
    assert.equal(caughtUp.stats.messages, 0);
    caughtUp.client.close();
  } finally {
    await restarted.close();
  }
  const disabled = await startTestRoom(root, false, undefined, false);
  try {
    const rejected = await dial(disabled.port, "randall", "-");
    await assert.rejects(rejected.next(), /closed/);
    const legacy = await join(disabled.port);
    assert.equal(legacy.stats.messages, 105 + replies.length);
    legacy.client.close();
  } finally {
    await disabled.close();
  }
  console.log("resume passed");
} finally {
  clearTimeout(timeout);
  Deno.removeSync(root, { recursive: true });
}
