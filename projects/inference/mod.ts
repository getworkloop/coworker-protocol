import { DatabaseSync } from "node:sqlite";
import { TextLineStream } from "jsr:@std/streams/text-line-stream";

export type Committed = {
  graphId: string;
  conversationId: string;
  messageId: string;
  text: string;
  disclosure?: boolean;
  guest?: boolean;
};
export type Result = {
  status:
    | "offline"
    | "denied"
    | "exhausted"
    | "busy"
    | "failed"
    | "answered"
    | "duplicate";
  receiptId: string;
  text?: string;
  intent?: { objective: string; deadline: string; criteria: string };
};
type Config = {
  dbPath: string;
  enabled?: boolean;
  rbel?: string;
  visitorLimit?: number;
};
const model = "gemini-3.1-flash-lite";
const endpoint = "http://127.0.0.1:11438/chat";
const encoder = new TextEncoder();

type Turn = { role: "user" | "assistant"; content: string };

async function generate(
  id: string,
  history: Turn[],
  instructions: string,
  text: string,
  delta: (s: string) => void,
) {
  const response = await fetch(endpoint, {
    method: "POST",
    redirect: "error",
    signal: AbortSignal.timeout(48000),
    headers: { "content-type": "application/json" },
    body: JSON.stringify({
      id,
      instructions,
      turns: [...history, { role: "user", content: text }],
    }),
  });
  if (!response.ok) throw Error("Vertex unavailable");
  const result = await response.json();
  if (
    result.model !== model || typeof result.answer !== "string" ||
    !result.answer.trim() || result.answer.length > 8192 ||
    !Number.isSafeInteger(result.tokens)
  ) {
    throw Error("Invalid Gemini response");
  }
  delta(result.answer);
  return { answer: result.answer, tokens: result.tokens };
}

// No free-form model output becomes a mutation. Capture only an anchored
// imperative followed by a literal objective and optional weekday.
function command(text: string) {
  const match =
    /^(?:please\s+)?(remember|record|create|save)\s+(?:this |an? |my )?(?:objective|goal|intent)(?: for me)?[.:,!\s]+(.+?)(?:\s+by\s+((?:next )?(?:Monday|Tuesday|Wednesday|Thursday|Friday|Saturday|Sunday)|\d{4}-\d\d-\d\d))?[.!]?$/i
      .exec(text.trim());
  return match
    ? [match[1].toLowerCase(), match[2].trim(), match[3] ?? ""]
    : ["", "", ""];
}

export function createResponder(config: Config) {
  const db = new DatabaseSync(config.dbPath);
  db.exec(`PRAGMA busy_timeout=1500;
 CREATE TABLE IF NOT EXISTS inference_receipts(
 id TEXT PRIMARY KEY, graph TEXT, room TEXT, message TEXT, started INTEGER, finished INTEGER,
 sponsored INTEGER, disclosed INTEGER, status TEXT, provider TEXT, tokens INTEGER,
 actor TEXT DEFAULT 'coworker', purpose TEXT DEFAULT 'workloop/participation@1',
 UNIQUE(graph,room,message));
 CREATE INDEX IF NOT EXISTS inference_units ON inference_receipts(provider,started);`);
  let worker: Deno.ChildProcess | undefined;
  let input: WritableStreamDefaultWriter<Uint8Array>;
  let output: ReadableStreamDefaultReader<string>;
  async function resolve(args: unknown[]) {
    if (!worker) {
      worker = new Deno.Command(config.rbel ?? "coworkers/bin/rbel", {
        args: [import.meta.dirname + "/worker.rbel.md"],
        stdin: "piped",
        stdout: "piped",
      }).spawn();
      input = worker.stdin.getWriter();
      output = worker.stdout.pipeThrough(new TextDecoderStream()).pipeThrough(
        new TextLineStream(),
      ).getReader();
    }
    await input.write(encoder.encode(JSON.stringify(args) + "\n"));
    while (true) {
      const { value, done } = await output.read();
      if (done) throw Error("CWR stopped");
      if (value === "nil") continue;
      return JSON.parse(value) as string[];
    }
  }
  // Serialize only admissions. Generation happens outside this queue and lock.
  let tail = Promise.resolve();
  async function admit(m: Committed) {
    const { graphId: g, conversationId: c, messageId: key, text } = m;
    const id = crypto.randomUUID();
    db.exec("BEGIN IMMEDIATE");
    try {
      const old = db.prepare(
        "SELECT id FROM inference_receipts WHERE graph=? AND room=? AND message=?",
      ).get(g, c, key);
      if (old) {
        return { status: "duplicate" as const, receiptId: String(old.id) };
      }
      const now = Date.now();
      const counts = db.prepare(
        `SELECT count(*) FILTER(WHERE graph=?) visitor,count(*) total,
 count(*) FILTER(WHERE graph=? AND started>?) recent,count(*) FILTER(WHERE started>?) global_count,
 count(*) FILTER(WHERE status='reserved') active,count(*) FILTER(WHERE status='reserved' AND graph=?) own
 FROM inference_receipts WHERE provider IS NOT NULL AND started>?`,
      ).get(g, g, now - 60000, now - 60000, g, now - 86400000)!;
      const sponsor = Number(config.enabled === true),
        share = Number(m.disclosure === true);
      const size = encoder.encode(text.trim()).length;
      let route = "offline",
        prompt = "",
        objective = "",
        deadline = "",
        criteria = "";
      if (sponsor) {
        try {
          [route, prompt, objective, deadline, criteria] = await resolve([
            sponsor,
            share,
            size,
            counts.visitor,
            Math.min(config.visitorLimit ?? 6, m.guest ? 12 : 100),
            counts.total,
            counts.recent,
            counts.global_count,
            counts.active,
            counts.own,
            ...command(share && size <= 2048 ? text : ""),
          ]);
        } catch {
          route = "failed";
        }
      }
      const reserved = route === "vertex-gemini";
      const status = reserved
        ? "reserved"
        : ["offline", "busy", "denied", "exhausted"].includes(route)
        ? route
        : "failed";
      db.prepare(
        `INSERT INTO inference_receipts(id,graph,room,message,started,finished,sponsored,disclosed,status,provider)
 VALUES(?,?,?,?,?,?,?,?,?,?)`,
      ).run(
        id,
        g,
        c,
        key,
        now,
        reserved ? null : now,
        sponsor,
        share,
        status,
        reserved ? "vertex/" + model : null,
      );
      db.exec("COMMIT");
      return {
        receiptId: id,
        status,
        prompt,
        intent: objective ? { objective, deadline, criteria } : undefined,
      };
    } finally {
      if (db.isTransaction) db.exec("ROLLBACK");
    }
  }
  // Only retain answered turns disclosed in this process. Never load old
  // journal text, failed sends, or messages from another graph or room.
  const context = new Map<string, { expires: number; turns: Turn[] }>();
  async function respond(
    message: Committed,
    onDelta: (s: string) => void = () => {},
  ): Promise<Result> {
    const m = { ...message };
    const admission = tail.then(() => admit(m));
    tail = admission.then(() => {}, () => {});
    const a = await admission;
    const { receiptId, status } = a;
    if (status !== "reserved") {
      return { receiptId, status: status as Result["status"] };
    }
    let result: Result = { receiptId, status: "failed" };
    let tokens = null;
    try {
      const key = JSON.stringify([m.graphId, m.conversationId]);
      for (const [id, item] of context) {
        if (item.expires <= Date.now()) context.delete(id);
      }
      const turns = context.get(key)?.turns ?? [];
      const recent = turns.slice(-8);
      while (
        recent.reduce((n, t) => n + encoder.encode(t.content).length, 0) > 4096
      ) recent.splice(0, 2);
      const generated = await generate(
        receiptId,
        recent,
        a.prompt!,
        m.text,
        onDelta,
      );
      context.set(key, {
        expires: Date.now() + 3600000,
        turns: [...recent.slice(-6), { role: "user", content: m.text }, {
          role: "assistant",
          content: generated.answer,
        }],
      });
      tokens = generated.tokens ?? null;
      result = {
        receiptId,
        status: "answered",
        text: generated.answer,
        intent: a.intent,
      };
    } catch { /* Failed attempts consume their unit. Never retry elsewhere. */ }
    db.prepare(
      "UPDATE inference_receipts SET status=?,finished=?,tokens=? WHERE id=?",
    ).run(result.status, Date.now(), tokens, receiptId);
    return result;
  }
  return Object.assign(respond, {
    async close() {
      await tail;
      if (worker) {
        await input.close();
        while (!(await output.read()).done) {}
        await worker.status;
      }
      db.close();
    },
  });
}
