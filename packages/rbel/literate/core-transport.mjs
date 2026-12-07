// Bootstrap transport only. Source parsing and compilation both execute in rbel.
import {readFileSync} from 'node:fs';
import {WasmValues, characterTree} from './wasm-values.mjs';
const [binary, operation, path] = process.argv.slice(2);
try {
  if (!['read', 'compile'].includes(operation)) throw Error('unknown core operation');
  const bytes = readFileSync(path);
  if (bytes.length > 524288) throw Error('source exceeds 512 KiB');
  const source = new TextDecoder('utf-8', {fatal:true}).decode(bytes);
  const module = new WebAssembly.Module(readFileSync(binary));
  const driver = new WasmValues(module,{pairCells:4194304});
  const request = driver.encode([operation, Array.from(source, char => ({char}))]);
  const answer = driver.choose(request);
  if (operation === 'read') {
    const pairs = value => {
      if (Array.isArray(value)) return value.map(pairs).reduceRight((tail, head) => ({pair:[head,tail]}), null);
      if (value && typeof value === 'object' && value.pair) return {pair:value.pair.map(pairs)};
      return value;
    };
    process.stdout.write(JSON.stringify(pairs(driver.decode(answer))) + '\n');
  } else {
    const chunks = characterTree(answer, driver.exports.memory, x => driver.pairp(x));
    for (const chunk of chunks) process.stdout.write(chunk);
  }
} catch (error) {
  console.error(`rbel core: ${error.message}`);
  process.exitCode = 1;
}
