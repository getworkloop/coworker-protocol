// Mount the RBel view, translate DOM ranges to code points and send reader events.
const one = s => document.querySelector(s);
const all = s => Array.from(document.querySelectorAll(s));
const panes = all('article');
const menus = all('header select');
const samples = all('template').map(t => t.content.textContent);
const dialog = one('dialog');
let selection;
let saving = false;

function rangeFor(mark, pane) {
  const chars = Array.from(pane.textContent);
  const offset = n => chars.slice(0, Number(n)).join('').length;
  const range = new Range();
  range.setStart(pane.firstChild, offset(mark.dataset.start));
  range.setEnd(pane.firstChild, offset(mark.dataset.end));
  return range;
}

function draw() {
  const highlights = {1: new Highlight(), '-1': new Highlight()};
  panes.forEach((pane, side) => {
    const i = menus[side].selectedIndex;
    menus[side].querySelectorAll('option').forEach((opt, j) =>
      opt.disabled = j === menus[1-side].selectedIndex);
    if (pane.dataset.take !== String(i)) {
      pane.dataset.take = i;
      pane.textContent = samples[i];
      pane.scrollTop = 0;
    }
    const marks = all('#notes [data-sample="' + i + '"]');
    for (const mark of marks) highlights[mark.dataset.score].add(rangeFor(mark, pane));
    pane.parentElement.querySelector('small').textContent = marks.length + (marks.length === 1 ? ' mark' : ' marks');
  });
  CSS.highlights.set('works', highlights[1]);
  CSS.highlights.set('miss', highlights[-1]);
}

function showReview(review) {
  one('main').hidden = review;
  one('aside').hidden = !review;
  one('#read').ariaPressed = String(!review);
  one('#review').ariaPressed = String(review);
}
one('#read').onclick = () => showReview(false);
one('#review').onclick = () => showReview(true);
menus[1].selectedIndex = 1;
menus.forEach(menu => menu.onchange = draw);
showReview(false);
draw();

function capture(pane) {
  const sel = getSelection();
  if (dialog.open || saving || !sel.rangeCount || !sel.toString().trim()) return;
  const r = sel.getRangeAt(0);
  if (r.startContainer !== pane.firstChild || r.endContainer !== pane.firstChild) return;
  const pos = n => Array.from(pane.textContent.slice(0,n)).length;
  selection = [Number(pane.dataset.take), pos(r.startOffset), pos(r.endOffset), r.toString()];
  sel.removeAllRanges();
  dialog.querySelector('q').textContent = selection[3];
  dialog.returnValue = '';
  dialog.showModal();
}
panes.forEach(pane => {
  pane.onmouseup = () => capture(pane);
  pane.onkeyup = e => { if (e.key === 'Enter') capture(pane); };
  pane.ontouchend = () => setTimeout(() => capture(pane), 350);
});
dialog.onclose = async () => {
  if (!dialog.returnValue) return dialog.querySelector('form').reset();
  const ok = await save({mark: [...selection, Number(dialog.returnValue), one('#comment').value, one('#feature').value]});
  if (ok) dialog.querySelector('form').reset();
  else { dialog.returnValue = ''; dialog.showModal(); }
};

one('aside').onsubmit = e => {
  e.preventDefault();
  const form = e.target;
  save({decision:[form.dataset.feature, form.querySelector('textarea').value, e.submitter.value]});
};
one('aside').onclick = e => {
  const mark = e.target.closest('[data-index]');
  if (!mark) return;
  const i = Number(mark.dataset.sample);
  const side = menus[1].selectedIndex === i ? 1 : 0;
  menus[side].selectedIndex = i;
  showReview(false);
  draw();
  const pane = panes[side];
  const range = rangeFor(mark, pane);
  pane.scrollTop += range.getBoundingClientRect().top - pane.getBoundingClientRect().top - 80;
  pane.scrollIntoView({block:'nearest'});
  getSelection().removeAllRanges();
  getSelection().addRange(range);
};

async function save(event) {
  if (saving) return false;
  saving = true;
  one('output').textContent = 'Saving…';
  one('aside').inert = true;
  try {
    const res = await fetch('/', {method:'POST', headers:{'Content-Type':'application/json'}, body:JSON.stringify(event)});
    if (!res.ok) throw Error();
    const next = new DOMParser().parseFromString(await res.text(), 'text/html');
    const aside = next.querySelector('aside');
    for (const form of all('aside form')) {
      const field = form.querySelector('textarea');
      if (field.value !== field.defaultValue && form.dataset.feature !== event.decision?.[0])
        aside.querySelector('[data-feature="'+form.dataset.feature+'"] textarea').value = field.value;
    }
    one('aside').replaceChildren(...aside.childNodes);
    one('#review').textContent = next.querySelector('#review').textContent;
    draw();
    one('output').textContent = 'Saved locally';
    return true;
  } catch {
    one('output').textContent = 'Save failed. Check the local room and retry.';
    return false;
  } finally {
    saving = false;
    one('aside').inert = false;
  }
}
