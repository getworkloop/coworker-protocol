import { RbelRuntime } from './runtime.ts';

self.onmessage = async ({data: source}) => {
  try {
    const response = await fetch('/_rbel/rbel.wasm');
    if (!response.ok) throw Error('Could not download RBel. Check the connection and try again.');
    const runtime = await RbelRuntime.create(await response.arrayBuffer(), new Map([['company.rbel.md', source]]));
    runtime.documentReplInit('~@/company.rbel.md');
    const read = (name: string) => {
      const line = runtime.documentReplSubmit(name).lines.join('\n');
      if (!line.startsWith('=> ')) throw Error(line || 'Missing result for '+name);
      return line.slice(3);
    };
    self.postMessage({decision: read('company/decision'), ledger: read('company/ledger')});
  } catch (error) {
    self.postMessage({error: error instanceof Error ? error.message : String(error)});
  }
};
