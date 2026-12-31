// Only bounded presentation state survives a mount. No graph snapshots or
// credentials go into history, URLs, or persistent browser storage.
export type Draft = { value: string; path: string; revision: string | number };
export class Entry {
  id = crypto.randomUUID();
  drafts = new Map<string, Draft>();
  expanded = new Set<string>();
  focus = "";
  scroll = 0;
  constructor(readonly address: string) {}
}

export function navigation(open: (entry: Entry) => () => void) {
  const entries: Entry[] = [];
  let current: Entry | undefined;
  let release: (() => void) | undefined;
  history.scrollRestoration = "manual";
  function leave() {
    if (current && release) current.scroll = scrollY;
    document.title = "";
    release?.();
    release = undefined;
  }
  function activate(entry: Entry) {
    current = entry;
    release = open(entry);
  }
  function visit(address: string, replace = false) {
    if (!/^cwp:\/\/[^\s]+$/.test(address)) throw Error("Invalid CWP address");
    leave();
    const entry = new Entry(address);
    entries.splice(replace ? 0 : entries.indexOf(current!) + 1);
    entries.push(entry);
    if (entries.length > 32) entries.shift();
    const state = { id: entry.id, address };
    if (replace) history.replaceState(state, "");
    else history.pushState(state, "");
    activate(entry);
  }
  addEventListener("popstate", ({ state }) => {
    leave();
    const entry = entries.find((e) => e.id === state?.id);
    if (entry) activate(entry);
    else if (state?.address) visit(state.address, true);
    else location.reload();
  });
  addEventListener("pagehide", leave);
  addEventListener("pageshow", (e) => {
    if (e.persisted && current && !release) activate(current);
  });
  return visit;
}
