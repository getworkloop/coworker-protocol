import { useEffect, useState } from "react";
import { createRoot } from "react-dom/client";
import { BfDsButton } from "ui/BfDsButton.tsx";
import { BfDsCard } from "ui/BfDsCard.tsx";
import { BfDsPill } from "ui/BfDsPill.tsx";
import { BfDsInput } from "ui/BfDsInput.tsx";
import { BfDsSelect } from "ui/BfDsSelect.tsx";

type Page = { version: number; controls: string[][] };
type NodeRow = { fields: string[]; children: NodeRow[] };
function tree(rows: string[][]) {
  const root: NodeRow[] = [];
  const stack = [root];
  for (const fields of rows) {
    if (fields[0] === "end") {
      if (stack.length > 1) stack.pop();
      continue;
    }
    const node: NodeRow = { fields, children: [] };
    stack.at(-1)!.push(node);
    if (fields[0] === "group") stack.push(node.children);
  }
  return root;
}

function Viewer() {
  const [page, update] = useState<Page>();
  const [busy, send] = useState("");
  const [error, warn] = useState("");
  const [values, set] = useState<Record<string, string>>({});
  useEffect(() => {
    const events = new EventSource("/events");
    events.onmessage = (e) => {
      update(JSON.parse(e.data));
      warn("");
    };
    events.onerror = () => {
      update(undefined);
      warn("Connection lost. Reconnecting…");
    };
    return () => events.close();
  }, []);
  async function invoke(id: string, field = id) {
    send(id);
    try {
      const response = await fetch("/invoke", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({
          version: page?.version,
          id,
          value: values[field] ?? "",
        }),
      });
      warn(
        response.ok
          ? ""
          : response.status === 409
          ? "Another action is in progress or this view changed. Check the latest state."
          : "Action declined",
      );
    } catch {
      warn("Could not confirm action");
    } finally {
      send("");
    }
  }
  function draw(rows: NodeRow[]): React.ReactNode {
    return rows.map(
      ({ fields: [kind, text, id, pending, ...choices], children }, i) => {
        switch (kind) {
          case "section":
            return <h2 key={text}>{text}</h2>;
          case "group":
            return (
              <details key={id}>
                <summary>
                  <span>{text}</span>
                  <small>{pending}</small>
                </summary>
                <div className="nested">{draw(children)}</div>
              </details>
            );
          case "line":
            return (
              <p key={i}>
                <b>{id}</b>
                {text}
              </p>
            );
          case "input":
            return (
              <div className="field" key={id}>
                <BfDsInput
                  label={text}
                  value={values[id] ?? ""}
                  disabled={!!busy}
                  onChange={(e) => set({ ...values, [id]: e.target.value })}
                />
              </div>
            );
          case "command":
            return (
              <BfDsButton
                key={id}
                variant={i ===
                    rows.findIndex((row) => row.fields[0] === "command")
                  ? "primary"
                  : "outline-secondary"}
                disabled={!!busy}
                onClick={() => invoke(id, pending)}
              >
                {busy === id ? "Saving…" : text}
              </BfDsButton>
            );
          case "heading":
            return <h1 key={i}>{text}</h1>;
          case "number":
            return (
              <aside key={i}>
                {id} <b>{text}</b>
              </aside>
            );
          case "badge":
            return <BfDsPill key={i} text={text} variant="info" />;
          case "text":
            return <strong key={i}>{text}</strong>;
          case "person":
          case "empty":
            return <span key={i}>{text}</span>;
          case "action":
            return (
              <section key={id}>
                {choices.length > 0 && (
                  <BfDsSelect
                    placeholder={choices[0]}
                    options={choices.slice(1).map((value) => ({
                      label: value,
                      value,
                    }))}
                    value={values[id] ?? ""}
                    onChange={(v) => set({ ...values, [id]: v })}
                    disabled={!!busy}
                  />
                )}
                <BfDsButton
                  disabled={!!busy || !!choices.length && !values[id]}
                  onClick={() => invoke(id)}
                >
                  {id === busy ? pending : text}
                </BfDsButton>
              </section>
            );
          case "session":
            return (
              <header key={i}>
                Signed in as <b>{text}</b>
              </header>
            );
        }
      },
    );
  }
  return (
    <main>
      {!page && !error && <span>Connecting…</span>}
      {error && <p role="alert">{error}</p>}
      {page && draw(tree(page.controls))}
    </main>
  );
}
createRoot(document.getElementById("root")!).render(
  <BfDsCard variant="outlined" size="large">
    <Viewer />
  </BfDsCard>,
);
