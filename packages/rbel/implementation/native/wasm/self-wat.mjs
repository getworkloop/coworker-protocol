// Self-hosting transport (larger explicit bounds, character tags).
// Transport only: JSON data -> values in Wasm memory -> character tree text.
// The module owns source validation and every compilation decision.
import { readFileSync } from "node:fs";
import {WasmValues, characterTree} from "../../../literate/wasm-values.mjs";

function main() {
  const [binary, input] = process.argv.slice(2);
  if (!binary || !input) {
    throw new Error("usage: self-wat.mjs EMITTER.wasm AST.json");
  }
  const module = new WebAssembly.Module(readFileSync(binary));
  if (WebAssembly.Module.imports(module).length) {
    throw new Error("emitter must have no imports");
  }
  const driver = new WasmValues(module,{pairCells:4194304});
  const {memory} = driver.exports;
  const bytes = readFileSync(input);
  if (bytes.length > 8388608) throw new Error("input exceeds 8 MiB");
  let result;
  try {
    result = driver.choose(driver.encode(JSON.parse(new TextDecoder('utf-8',{fatal:true}).decode(bytes))));
  } catch (error) {
    throw new Error(`Wasm emitter rejected input: ${error.message}`);
  }
  for (const chunk of characterTree(result, memory, x => driver.pairp(x))) process.stdout.write(chunk);
}

try {
  main();
} catch (error) {
  console.error(`emission failed: ${error.message}`);
  process.exitCode = 1;
}
