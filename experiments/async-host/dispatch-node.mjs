import { readFile } from "node:fs/promises";
import { run } from "./dispatch-shared.mjs";
const bytes = await readFile(process.argv[2] ?? "/tmp/rbel-async-spike.wasm");

const adapter = await readFile("areas/cwr/adapters/openresponses.rbel.md", "utf8");
const block = adapter.match(/```rbel code=openresponses\n([\s\S]*?)\n```/);
if (!block) throw Error("OpenResponses adapter code block not found");
// The spike evaluates expressions without the document loader.
const source = block[1].replace("(namespace cwr)", "")
  .replace("(export adapters/openresponses/create)", "")
  .replace("(define-function adapters/", "(define-function cwr/adapters/");
console.log("DISPATCH_NODE_OK", JSON.stringify(await run(await WebAssembly.compile(bytes), source)));
