import { RbelRuntime } from './runtime.ts';

self.onmessage = async ({data: {source, examples}}) => {
  try {
    const response = await fetch('/_rbel/rbel.wasm');
    if (!response.ok) throw Error('Could not download RBel. Check the connection and try again.');
    const files = new Map<string,string>([['company.rbel.md', source]]);
    // Loading from the interactive prompt checks examples in document order.
    if (examples) files.set('prompt.bel', 'nil');
    const runtime = await RbelRuntime.create(await response.arrayBuffer(), files);
    if (examples) {
      runtime.documentReplInit('~@/prompt.bel');
      const result = runtime.documentReplSubmit('(load "company.rbel.md")').lines.join('\n');
      if (result !== '=> nil') throw Error(result || 'No result from RBel');
      self.postMessage({passed: true});
      return;
    }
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
