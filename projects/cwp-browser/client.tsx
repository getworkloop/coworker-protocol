import { authorizedFetch, claim, resume, signIn } from "./browser.js";
import { consume } from "./stream.ts";
import { createRoot } from "react-dom/client";
import { flushSync } from "react-dom";
import { draw, type View } from "./registry.tsx";
import { type Entry, navigation } from "./navigation.ts";

const root = createRoot(document.getElementById("root")!);
function failure() {
  root.render(
    <main role="alert">
      Unable to open this view.{" "}
      <button onClick={() => location.reload()}>Try again</button>
    </main>,
  );
}
async function post(route: string, body: unknown, keepalive = false) {
  const response = await authorizedFetch(route, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(body),
    keepalive,
  });
  if (!response.ok) throw Error("Request declined");
  return response;
}
function mount(state: Entry, entry: string) {
  const scope = { entry, address: state.address, mount: crypto.randomUUID() };
  const params = new URLSearchParams(scope);
  const controller = new AbortController();
  const pending = new Set<string>();
  let current: View | undefined, active = true, restore = true, error = "";
  let controls: ReturnType<typeof draw>;
  function redraw() {
    if (!active || !current) return;
    const view = current;
    controls = draw(view, {
      entry: state,
      pending,
      redraw: () => {
        error = "";
        redraw();
      },
      invoke,
      visit,
      capability,
    });
    flushSync(() =>
      root.render(
        <>{controls.content}{error && <div role="alert">{error}</div>}</>,
      )
    );
    if (restore) {
      restore = false;
      if (state.focus) {
        document.querySelector<HTMLElement>(
          '[data-field="' + CSS.escape(state.focus) + '"] :is(input,textarea)',
        )?.focus({ preventScroll: true });
      }
      if (state.scroll || !document.activeElement?.matches("input,textarea")) {
        scrollTo(0, state.scroll);
      }
      // Reopen only branches still present in the new authorized view.
      for (const path of state.expanded) {
        const id = controls.disclosures.get(path);
        if (id) void invoke(id, "", "open");
      }
    }
  }
  async function run(id: string, action: () => Promise<void>) {
    if (!active || !current || pending.has(id)) return;
    pending.add(id);
    error = "";
    redraw();
    try {
      await action();
    } catch {
      error =
        "Could not confirm the action. Check the current view and try again.";
    } finally {
      pending.delete(id);
      redraw();
    }
  }
  function invoke(id: string, field: string, value?: string) {
    const draft = state.drafts.get(field);
    if (!current) return;
    const version = current.version;
    return run(id, async () => {
      const revision = controls.revisions.get(field);
      if (draft && revision != null && draft.revision !== revision) {
        error = "This field changed. Review the latest value before saving.";
        return;
      }
      const result = await post("invoke", {
        ...scope,
        id,
        value: value ?? draft?.value ?? controls.defaults.get(field) ?? "",
        version,
        revision: draft?.revision ?? revision,
        requestId: crypto.randomUUID(),
      });
      if (result.headers.get("content-type")?.includes("application/json")) {
        const next = await result.json();
        if (active && next?.address) visit(next.address);
        else if (active && next?.back) history.back();
      }
      if (draft && state.drafts.get(field) === draft) {
        state.drafts.delete(field);
      }
    });
  }
  function capability(id: string) {
    return run(id, async () => {
      if (id !== "passkey.create" && id !== "passkey.get") throw Error();
      await (id === "passkey.create" ? claim() : signIn());
      location.reload();
    });
  }
  async function listen() {
    try {
      const response = await authorizedFetch("events?" + params, {
        signal: controller.signal,
        cache: "no-store",
        headers: { Accept: "text/event-stream" },
      });
      await consume(response, (value) => {
        if (!active) return;
        const view = value as View;
        if (!view?.tree) throw Error();
        const focused = document.activeElement;
        const follow = !!current && focused?.matches("textarea") &&
          focused.getBoundingClientRect().bottom <= innerHeight;
        current = view;
        document.title = view.title || "";
        redraw();
        if (
          follow && focused?.isConnected &&
          focused.getBoundingClientRect().bottom > innerHeight
        ) {
          focused.closest(".field")?.parentElement?.scrollIntoView({
            block: "nearest",
          });
        }
      });
    } catch {
      controller.abort();
    }
    if (active) {
      current = undefined;
      document.title = "";
      state.drafts.clear();
      state.expanded.clear();
      failure();
    }
  }
  void listen();
  return () => {
    active = false;
    controller.abort();
    flushSync(() => root.render(null));
    void post("release", scope, true).catch(() => {});
  };
}
let token = "";
const visit = navigation((entry) => mount(entry, token));
async function start() {
  await resume();
  const response = await authorizedFetch("entrypoint", { cache: "no-store" });
  if (!response.ok) throw Error();
  const { address, title, entry } = await response.json();
  token = entry;
  document.title = title;
  visit(address, true);
}
start().catch(failure);
