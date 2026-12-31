import { createIdentity } from "../../areas/cwr/graph-server/controllers/mod.ts";
import { createResponder } from "../inference/mod.ts";
import { DatabaseSync } from "node:sqlite";
import { createHash } from "node:crypto";
import { Worker } from "./worker.ts";

const [dataDir, port = "45131", mode] = Deno.args;
const origin = Deno.env.get("GRAPH_LAB_ORIGIN") ?? "http://localhost:" + port;
const identity = createIdentity({ dataDir, origin, provisional: true });
const respond = createResponder({
  dbPath: dataDir + "/budget.sqlite",
  get enabled() {
    if (mode !== "vertex") return false;
    if (origin.startsWith("http://")) return true;
    try {
      return Deno.readTextFileSync("/run/first-lab-mode").trim() ===
        "MODE=vertex";
    } catch {
      return false;
    }
  },
  visitorLimit: 100,
  rbel: Deno.cwd() + "/first-worker",
});
const db = new DatabaseSync(dataDir + "/first.sqlite");
db.exec(`PRAGMA journal_mode=WAL;
PRAGMA synchronous=FULL;
CREATE TABLE IF NOT EXISTS journal(
 graph TEXT, seq INTEGER, request TEXT, event TEXT, status TEXT, committed INTEGER,
 PRIMARY KEY(graph,seq), UNIQUE(graph,request));
UPDATE journal SET status='unavailable' WHERE status='pending';`);
const worker = new Worker();
const encode = new TextEncoder();
const json = Response.json;
const deny = (status = 403) => new Response(null, { status });
let address = "", title = "";
const assets = new Map<string, [string, Uint8Array<ArrayBuffer>]>();
for (
  const [key, file, mime] of [
    ["", "tmp/cwp-browser/index.html", "text/html"],
    ["style.css", "tmp/cwp-browser/style.css", "text/css"],
    ["client.js", "tmp/cwp-browser/client.js", "text/javascript"],
    [
      "browser.js",
      "areas/cwr/graph-server/controllers/browser.js",
      "text/javascript",
    ],
  ]
) {
  assets.set(key, [mime + "; charset=utf-8", Deno.readFileSync(file)]);
}
type Session = NonNullable<ReturnType<typeof identity.authenticatePersonal>>;
type Mount = {
  user: Session;
  graph: string;
  detail: string;
  address: string;
  close: () => void;
  send: (data: string) => void;
};
const mounts = new Map<string, Mount>();
const history = db.prepare(
  "SELECT event,status FROM journal WHERE graph=? ORDER BY seq",
);
const append = db.prepare("INSERT INTO journal VALUES(?,?,?,?,?,?)");
function read(graph: string) {
  const rows = history.all(graph);
  return {
    events: rows.map((r) => JSON.parse(String(r.event)) as string[]),
    status: String(rows.filter((r) => r.status !== null).at(-1)?.status ?? ""),
  };
}
const empty = new Map<boolean, unknown>();
for (const guest of [true, false]) {
  const [tree, , , appAddress, appTitle] = await worker.evaluate("g-0", 0, [], [
    "",
    guest ? "guest" : "",
    "",
  ]);
  address = appAddress;
  title = appTitle;
  empty.set(guest, JSON.parse(tree));
}
async function render(m: Mount) {
  if (m.user.signal.aborted) return m.close();
  const { events, status } = read(m.graph);
  const tree = !events.length && !m.detail
    ? empty.get(m.user.provisional)
    : JSON.parse(
      (await worker.evaluate(m.graph, events.length, events, [
        m.detail,
        m.user.provisional ? "guest" : "",
        status,
      ]))[0],
    );
  if (!m.user.signal.aborted) {
    m.send(
      "data: " + JSON.stringify({ title, version: events.length, tree }) +
        "\n\n",
    );
  }
}
async function publish(graph: string) {
  for (const m of mounts.values()) {
    if (m.graph === graph) {
      try {
        await render(m);
      } catch {
        m.close();
      }
    }
  }
}
function stream(
  req: Request,
  user: Session,
  graph: string,
  key: string,
  target: string,
  detail: string,
) {
  if (mounts.size >= 64 || mounts.has(key)) return deny(429);
  let close = () => {};
  const body = new ReadableStream<Uint8Array>({
    start(controller) {
      const send = (data: string) => {
        if (mounts.has(key)) controller.enqueue(encode.encode(data));
      };
      const heartbeat = setInterval(() => send(": live\n\n"), 20000);
      close = () => {
        if (!mounts.delete(key)) return;
        clearInterval(heartbeat);
        // Abort and explicit release can race. Only the last consumer cancels.
        if (
          ![...mounts.values()].some((other) =>
            other.graph === graph && other.detail === detail
          )
        ) {
          void worker.exclusive(async () => {
            const { events } = read(graph);
            if (
              !events.length ||
              [...mounts.values()].some((other) =>
                other.graph === graph && other.detail === detail
              )
            ) return;
            await worker.evaluate(graph, events.length, events, [
              "release",
              detail,
            ]);
            console.info("released", detail ? "detail" : "conversation");
          }).catch(() => console.error("Release failed"));
        }
        req.signal.removeEventListener("abort", close);
        user.signal.removeEventListener("abort", close);
        try {
          controller.close();
        } catch { /* client closed */ }
      };
      const m = { user, graph, detail, address: target, close, send };
      mounts.set(key, m);
      req.signal.addEventListener("abort", close, { once: true });
      user.signal.addEventListener("abort", close, { once: true });
      if (req.signal.aborted || user.signal.aborted) close();
      else worker.exclusive(() => render(m)).catch(close);
    },
    cancel() {
      close();
    },
  });
  return new Response(body, {
    headers: { "content-type": "text/event-stream", "x-accel-buffering": "no" },
  });
}
async function commit(
  graph: string,
  request: string,
  event: string[],
  status: string | null,
  signal?: AbortSignal,
) {
  const { events } = read(graph);
  if (events.length >= 320 || signal?.aborted) throw Error("Unavailable");
  const [_, source, grant] = await worker.evaluate(graph, events.length, [
    ...events,
    event,
  ], []);
  try {
    if (signal?.aborted) throw Error("Expired");
    append.run(
      graph,
      events.length + 1,
      request,
      JSON.stringify(event),
      status,
      Date.now(),
    );
  } catch (e) {
    worker.reset();
    throw e;
  }
  console.info("commit", event[0], events.length + 1, Date.now());
  return { source, grant };
}
async function answer(
  graph: string,
  request: string,
  text: string,
  source: string,
  grant: string,
  guest: boolean,
) {
  const result = await respond({
    graphId: graph,
    conversationId: graph + "/conversation/0",
    messageId: source,
    text,
    disclosure: grant === "vertex-gemini",
    guest,
  }).catch(() => ({
    status: "failed" as const,
    text: undefined,
    intent: undefined,
  }));
  await worker.exclusive(async () => {
    let status = result.status === "answered"
      ? ""
      : result.status === "busy"
      ? "busy"
      : result.status === "exhausted"
      ? "exhausted"
      : result.status === "failed"
      ? "failed"
      : "unavailable";
    if (result.status === "answered" && result.text) {
      const i = result.intent;
      try {
        await commit(graph, "reply/" + source, [
          "reply",
          "reply/" + source,
          result.text,
          source,
          i?.objective ?? "",
          i?.deadline ?? "",
          i?.criteria ?? "",
        ], null);
      } catch {
        status = "failed";
      }
    }
    db.prepare("UPDATE journal SET status=? WHERE graph=? AND request=?").run(
      status,
      graph,
      request,
    );
    console.info("inference", result.status, Date.now());
    await publish(graph);
  });
}
async function route(req: Request) {
  const url = new URL(req.url);
  if (
    req.headers.get("host") !== new URL(origin).host ||
    !url.pathname.startsWith("/first/")
  ) return deny();
  const path = url.pathname.slice(7);
  const asset = assets.get(path);
  if (asset && req.method === "GET") {
    return new Response(asset[1], { headers: { "content-type": asset[0] } });
  }
  if (
    req.method === "POST" &&
    (req.headers.get("origin") !== origin ||
      Number(req.headers.get("content-length") ?? Infinity) > 32768)
  ) return deny();
  const internal = new Request(origin + "/" + path + url.search, req);
  if (path.startsWith("identity/")) return await identity.handle(internal);
  const user = identity.authenticatePersonal(internal);
  if (!user) return deny(401);
  const graph = "g-" +
    createHash("sha256").update(user.principal).digest("hex");
  if (path === "entrypoint" && req.method === "GET") {
    return json({ address, title, entry: user.deviceRef });
  }
  const body = req.method === "GET"
    ? Object.fromEntries(url.searchParams)
    : await internal.json();
  if (
    body.entry !== user.deviceRef || typeof body.mount !== "string" ||
    !/^[-a-f0-9]{36}$/.test(body.mount)
  ) return deny();
  const key = user.deviceRef + "/" + body.mount;
  if (path === "events" && req.method === "GET") {
    const detail = body.address?.startsWith(address + "/intent/")
      ? body.address.slice(address.length + 8)
      : "";
    if (body.address !== address && !/^[1-9]\d{0,2}$/.test(detail)) {
      return deny();
    }
    return stream(req, user, graph, key, body.address, detail);
  }
  const m = mounts.get(key);
  if (!m && req.method === "POST" && path === "release") return json({});
  if (
    req.method !== "POST" || !m || m.graph !== graph ||
    m.address !== body.address || m.user.signal !== user.signal
  ) return deny();
  if (path === "release") {
    m.close();
    return json({});
  }
  if (path !== "invoke") return deny(404);
  const { id, requestId, value, revision } = body;
  if (
    typeof id !== "string" || typeof requestId !== "string" ||
    !/^[-a-f0-9]{36}$/.test(requestId) || typeof value !== "string"
  ) return deny();
  if (id === "close-intent") return json({ back: true });
  const open = /^open-intent\/([1-9]\d{0,2})$/.exec(id);
  if (open) return json({ address: address + "/intent/" + open[1] });
  const edit = /^edit-deadline\/([1-9]\d{0,2})\/(\d{1,4})$/.exec(id);
  if (
    !value.trim() || value.length > (edit ? 128 : 2048) ||
    (!edit && id !== "send")
  ) return deny(400);
  if (edit && (m.detail !== edit[1] || String(revision) !== edit[2])) {
    return deny(409);
  }
  return await worker.exclusive(async () => {
    if (user.signal.aborted) return deny();
    if (
      db.prepare("SELECT 1 FROM journal WHERE graph=? AND request=?").get(
        graph,
        requestId,
      )
    ) return json({});
    const event = edit
      ? ["edit", edit[2], value, edit[1], "", "", ""]
      : ["send", requestId, value, "", "", "", ""];
    const { source, grant } = await commit(
      graph,
      requestId,
      event,
      edit ? null : "pending",
      user.signal,
    );
    await publish(graph);
    if (!edit) {
      void answer(graph, requestId, value, source, grant, user.provisional)
        .catch(() => console.error("Response failed"));
    }
    return json({});
  });
}
Deno.serve({ hostname: "127.0.0.1", port: Number(port) }, async (req) => {
  const response = await route(req).catch(() => deny(409));
  response.headers.set("cache-control", "no-store");
  response.headers.set(
    "content-security-policy",
    "default-src 'none'; script-src 'self'; style-src 'self' 'unsafe-inline'; connect-src 'self'; img-src 'self' data:; frame-ancestors 'none'; base-uri 'none'; form-action 'none'",
  );
  return response;
});
