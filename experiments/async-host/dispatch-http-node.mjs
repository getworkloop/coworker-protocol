import { readFile } from "node:fs/promises";
import { createServer } from "node:http";
import { run } from "./dispatch-http-shared.mjs";
const server = createServer((_req, res) => res.end("41"));
await new Promise(resolve => server.listen(0, "127.0.0.1", resolve));
try {
  const binary = await readFile(process.argv[2] ?? "/tmp/rbel-async-spike.wasm");
  console.log("DISPATCH_HTTP_NODE_OK", JSON.stringify(await run(await WebAssembly.compile(binary), "http://127.0.0.1:" + server.address().port + "/value")));
} finally { await new Promise(resolve => server.close(resolve)); }
