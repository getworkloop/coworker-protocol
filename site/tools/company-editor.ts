const original = document.querySelector<HTMLTextAreaElement>('#original')!.value;
const fields = [...document.querySelectorAll<HTMLTextAreaElement>('textarea[data-start]')];
const run = document.querySelector<HTMLButtonElement>('#run-pack')!;
const check = document.querySelector<HTMLButtonElement>('#check-examples')!;
const status = document.querySelector<HTMLElement>('#pack-status')!;
const ledger = document.querySelector<HTMLElement>('#pack-ledger')!;
const reset = document.querySelector<HTMLButtonElement>('#reset-pack')!;
let worker: Worker | undefined;

// The Markdown renderer gives each fence a line range in the original file.
// Replace from the bottom so adding lines never moves the next edit.
function source() {
  const lines = original.split('\n');
  for (const field of fields.slice().reverse()) {
    lines.splice(Number(field.dataset.start), Number(field.dataset.count), field.value);
  }
  return lines.join('\n');
}

function finish(message: string, result = '') {
  worker?.terminate();
  worker = undefined;
  run.disabled = check.disabled = false;
  run.textContent = 'Run pack';
  check.textContent = 'Check examples';
  status.textContent = message;
  ledger.textContent = result;
  ledger.hidden = !result;
}
function changed() {
  reset.disabled = fields.every(field => field.value === field.defaultValue);
  finish(reset.disabled ? 'Original pack · $100 limit' : 'Edited locally · Run to see the result');
}
for (const field of fields) field.addEventListener('input', changed);
reset.onclick = () => {
  if (!confirm('Discard all edits and restore the original pack?')) return;
  for (const field of fields) field.value = field.defaultValue;
  changed();
};
run.onclick = () => execute(false);
check.onclick = () => execute(true);
function execute(examples: boolean) {
  if (worker) return finish('Run stopped.');
  finish(examples ? 'Checking examples in order…' : 'Running a fresh company… This can take a few minutes.');
  worker = new Worker('/_rbel/company-worker.js', {type:'module'});
  (examples ? run : check).disabled = true;
  (examples ? check : run).textContent = 'Stop';
  worker.onerror = () => finish('Could not start RBel. Try again.');
  worker.onmessage = ({data}) => {
    if (data.error) return finish(examples ? 'Example check failed' : 'Run failed', data.error);
    if (examples) return finish('All examples passed.');
    const decision = data.decision === 'support' ? 'Support handled payment 42 on its own.'
      : data.decision === 'founder' ? 'The founder approved payment 42.' : 'Decision: '+data.decision;
    finish(decision, 'Ledger · newest first\n'+data.ledger);
  };
  worker.postMessage({source: source(), examples});
}
document.querySelector<HTMLButtonElement>('#download-pack')!.onclick = () => {
  const link = document.createElement('a');
  link.href = URL.createObjectURL(new Blob([source()], {type:'text/markdown;charset=utf-8'}));
  link.download = 'company.rbel.md';
  link.click();
  setTimeout(() => URL.revokeObjectURL(link.href), 30000);
};
changed();
