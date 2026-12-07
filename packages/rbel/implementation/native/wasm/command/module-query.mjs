// Filesystem-free source-bundle transport. Every semantic decision executes in rbel.
import {readFileSync} from 'node:fs';
import {WasmValues, characterTree} from '../../../../literate/wasm-values.mjs';
const [binary, requestPath, mode = 'value'] = process.argv.slice(2);
try {
  if (!['value', 'wat', 'selectors', 'check'].includes(mode)) throw Error('invalid module transport mode');
  const request = JSON.parse(new TextDecoder('utf-8', {fatal:true}).decode(readFileSync(requestPath)));
  const module = new WebAssembly.Module(readFileSync(binary));
  const createDriver = () => new WasmValues(module, {pairCells: 4194304});
  if (mode === 'selectors' || mode === 'check') {
    const checking = mode === 'check';
    const sessions = checking ? request : [request.map(selector => ({selector}))];
    let passed = 0, shown = 0;
    for (const session of sessions) {
      const driver = createDriver();
      try {
        for (const item of session) {
          const {selector, location, name} = item;
          const description = checking
            ? `${location}: example${name ? ' ' + name : ''}`
            : `example ${selector}`;
          let answer;
          try {
            answer = driver.choose(driver.encode(selector));
          } catch (error) {
            throw Error(`${description} failed: ${error.message}`);
          }
          if (checking ? item.show : driver.pairp(answer)) {
            const value = Buffer.concat(characterTree(answer, driver.exports.memory, x => driver.pairp(x))).toString('utf8');
            if (checking) process.stdout.write(`${location}: ${name ? name + ': ' : ''}${value}\n`);
            ++shown;
          } else {
            if (answer !== 1) throw Error(`${description} failed`);
            ++passed;
          }
        }
      } finally { driver.destroy(); }
    }
    if (checking) console.error(`checked ${passed} example${passed === 1 ? '' : 's'}${shown ? `, showed ${shown} result${shown === 1 ? '' : 's'}` : ''}`);
    else process.stdout.write(JSON.stringify({passed, ...(shown ? {shown} : {})}) + '\n');
  } else {
    const driver = createDriver();
    try {
      if (mode === 'wat' && request[0] === 'check-bundle') driver.exports.enable_pair_growth();
      const answer = driver.choose(driver.encode(request));
      if (mode === 'value') process.stdout.write(JSON.stringify(driver.decode(answer)) + '\n');
      else driver.withRoots([answer], () => {
        const chunks = characterTree(answer, driver.exports.memory, x => driver.pairp(x));
        for (const chunk of chunks) process.stdout.write(chunk);
      });
    } finally { driver.destroy(); }
  }
} catch (error) {
  console.error(`rbel module frontend: ${error.message}`);
  process.exitCode = 1;
}
