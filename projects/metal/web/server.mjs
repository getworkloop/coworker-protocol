import { createServer } from "node:http";
import { readFileSync } from "node:fs";
import { spawn } from "node:child_process";
import { createInterface } from "node:readline";

const files = new Map([
  ["/", [
    "text/html; charset=utf-8",
    '<!doctype html><meta name="viewport" content="width=device-width,initial-scale=1"><title>Live views</title><link rel="stylesheet" href="/style.css"><body class="light"><div id="root"></div><script src="/client.js"></script>',
  ]],
  ["/client.js", [
    "text/javascript",
    readFileSync("tmp/local-views/client.js"),
  ]],
  ["/style.css", ["text/css", readFileSync("tmp/local-views/style.css")]],
]);
const host = spawn(process.env.METAL_RBEL || "coworkers/bin/rbel", [process.argv[2]], {
  stdio: ["pipe", "pipe", "inherit"],
});
host.on("exit", () => process.exit(1));
process.on("exit", () => host.kill());
const lines = createInterface({ input: host.stdout })[Symbol.asyncIterator]();
const slots = Array.from(
  { length: Number(process.argv[3]) },
  () => ({ streams: new Set(), version: 0 }),
);
function push(slot, res) {
  res.write(
    "data: " +
      JSON.stringify({ version: slot.version, controls: slot.controls }) +
      "\n\n",
  );
}
function deliver(i, controls) {
  const slot = slots[i];
  if (JSON.stringify(slot.controls) === JSON.stringify(controls)) return;
  slot.controls = controls;
  slot.version++;
  for (const res of slot.streams) push(slot, res);
}
let streaming = false;
async function receive() {
  for (;;) {
    const { value: status, done } = await lines.next();
    if (done) throw Error("Host closed");
    if (status === "nil") continue;
    if (status === "stream") {
      streaming = true;
      continue;
    }
    if (streaming) {
      if (!status.startsWith("page ")) return status;
      const i = Number(status.slice(5));
      if (!Number.isInteger(i) || !slots[i]) throw Error("Unknown slot");
      deliver(i, JSON.parse((await lines.next()).value));
      continue;
    }
    const pages = [];
    for (const slot of slots) pages.push(JSON.parse((await lines.next()).value));
    pages.forEach((page, i) => deliver(i, page));
    return status;
  }
}
if (await receive() !== "ready") throw Error("Host failed to initialize");
let pending = false;
slots.forEach((slot, index) => {
  const port = Number(process.env.PORT || 19262) + index;
  const address = "127.0.0.1:" + port;
  createServer(async (req, res) => {
    res.setHeader("Cache-Control", "no-store");
    res.setHeader(
      "Content-Security-Policy",
      "default-src 'self'; style-src 'self' 'unsafe-inline'; frame-ancestors 'none'",
    );
    const end = (status) => res.writeHead(status).end();
    if (
      req.headers.host !== address ||
      (req.headers.origin && req.headers.origin !== "http://" + address)
    ) return end(403);
    if (req.method === "GET") {
      if (req.url === "/events") {
        res.writeHead(200, { "Content-Type": "text/event-stream" });
        slot.streams.add(res);
        res.on("close", () => slot.streams.delete(res));
        return push(slot, res);
      }
      const asset = files.get(req.url);
      if (!asset) return end(404);
      return res.writeHead(200, { "Content-Type": asset[0] }).end(asset[1]);
    }
    if (req.method !== "POST" || req.url !== "/invoke") return end(404);
    if (
      !req.headers.origin || req.headers["content-type"] !== "application/json"
    ) return end(403);
    let payload;
    try {
      let body = "";
      req.setEncoding("utf8");
      for await (const chunk of req) {
        body += chunk;
        if (body.length > 4096) return end(413);
      }
      payload = JSON.parse(body);
    } catch {
      return end(400);
    }
    const { version, id, value } = payload ?? {};
    if (
      typeof id !== "string" || typeof value !== "string" ||
      Object.keys(payload).length !== 3
    ) return end(400);
    if (pending || version !== slot.version) return end(409);
    pending = true;
    host.stdin.write(JSON.stringify([String(index), id, value]) + "\n");
    let outcome = await receive();
    while (outcome === "progress") outcome = await receive();
    pending = false;
    end(outcome === "ok" ? 204 : 403);
  }).listen(port, "127.0.0.1", () => console.log("http://" + address));
});
