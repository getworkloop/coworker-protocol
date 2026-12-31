import { BfDsButton } from "ui/BfDsButton.tsx";
import { BfDsCard } from "ui/BfDsCard.tsx";
import { BfDsPill } from "ui/BfDsPill.tsx";
import { BfDsInput } from "ui/BfDsInput.tsx";
import { BfDsSimpleTextArea } from "ui/BfDsSimpleTextArea.tsx";
import { Fragment } from "react";
import type { Entry } from "./navigation.ts";

type Props = {
  sidebar?: Node;
  address?: string;
  capability?: string;
  pendingLabel?: string;
  key?: string;
  field?: string;
  title?: string;
  subtitle?: string;
  label?: string;
  placeholder?: string;
  value?: string;
  variant?: string;
  gap?: string;
  justify?: string;
  disabled?: boolean;
  autoFocus?: boolean;
  onClick?: string;
  onSubmit?: string;
  revision?: number | string;
};
export type Node = [
  string,
  Props | string[][] | null,
  (Node | string | null)[] | null,
];
export type View = { tree: Node; version: number; title?: string };
type Context = {
  entry: Entry;
  pending: Set<string>;
  redraw: () => void;
  visit: (address: string) => void;
  capability: (id: string) => void;
  invoke: (id: string, field: string, value?: string) => void;
};
function choose<T extends string>(v: string | undefined, ...allowed: T[]) {
  return allowed.find((x) => x === v);
}
export function draw(view: View, ctx: Context) {
  const fields = new Set<string>();
  const disclosures = new Map<string, string>();
  const revisions = new Map<string, string | number>();
  const defaults = new Map<string, string>();
  function render(node: Node | string | null, parent: string): React.ReactNode {
    if (node == null || typeof node === "string") return node;
    if (Array.isArray(node[0]) || node[0] == null) {
      return node.map((child) => render(child as Node, parent));
    }
    const [tag, raw, items] = node;
    const p: Props = Array.isArray(raw) ? Object.fromEntries(raw) : raw ?? {};
    const key = p.key || p.onClick || p.capability || p.field;
    const path = parent + "/" + tag + ":" + encodeURIComponent(key || "");

    const children = () => (items ?? []).map((item) => render(item, path));
    const layout = [
      choose(p.gap, "sm", "lg"),
      choose(p.justify, "between", "end"),
    ].join(" ");
    const field = p.field ?? p.key ?? "";
    const submit = p.onSubmit;
    switch (tag) {
      case "bfds/Page":
        return (
          <main key={key} className={"stack " + layout}>
            {p.sidebar && <aside>{render(p.sidebar, path)}</aside>}
            {children()}
          </main>
        );
      case "bfds/Inline":
        return <div key={key} className={"inline " + layout}>{children()}</div>;
      case "bfds/Stack":
        return <div key={key} className={"stack " + layout}>{children()}</div>;
      case "bfds/List":
        return <ul key={key} className="stack">{children()}</ul>;
      case "bfds/ListItem":
        return <li key={key}>{children()}</li>;
      case "bfds/Heading":
        return p.variant === "secondary"
          ? <h2 key={key}>{children()}</h2>
          : <h1 key={key}>{children()}</h1>;
      case "bfds/Text":
        return (
          <p key={key} className={choose(p.variant, "muted")}>{children()}</p>
        );
      case "bfds/TextStack":
        return (
          <div key={key}>
            <strong>{p.title}</strong>
            <p className="muted">{p.subtitle}</p>
          </div>
        );
      case "bfds/Card":
        return (
          <BfDsCard
            key={key}
            header={p.title}
            variant={choose(p.variant, "outlined", "flat", "elevated") ??
              "outlined"}
          >
            <div className={"stack " + layout}>{children()}</div>
          </BfDsCard>
        );
      case "bfds/Badge":
        return (
          <BfDsPill
            key={key}
            text={items?.join("")}
            variant={choose(
              p.variant,
              "secondary",
              "success",
              "error",
              "warning",
              "info",
            )}
          />
        );
      case "bfds/Button": {
        const id = p.capability || p.onClick;
        const pending = id && ctx.pending.has(id);
        return (
          <BfDsButton
            key={key}
            variant={choose(
              p.variant,
              "primary",
              "secondary",
              "outline",
              "ghost",
            )}
            disabled={!!(!id && !p.address || p.disabled || pending)}
            onClick={() =>
              p.address
                ? ctx.visit(p.address)
                : p.capability
                ? ctx.capability(p.capability)
                : id && ctx.invoke(id, p.field ?? "")}
          >
            {pending && p.pendingLabel ? p.pendingLabel : children()}
          </BfDsButton>
        );
      }
      case "bfds/Disclosure": {
        if (!p.key || !p.onClick) {
          throw Error("Missing disclosure key or action");
        }
        if (disclosures.has(path)) throw Error("Duplicate disclosure key");
        disclosures.set(path, p.onClick);
        const expanded = ctx.entry.expanded.has(path);
        return (
          <section key={key}>
            <BfDsButton
              aria-expanded={expanded}
              disabled={ctx.pending.has(p.onClick)}
              onClick={() => {
                if (expanded) ctx.entry.expanded.delete(path);
                else ctx.entry.expanded.add(path);
                ctx.invoke(p.onClick!, "", expanded ? "closed" : "open");
              }}
            >
              {p.label}
            </BfDsButton>
            {expanded && children()}
          </section>
        );
      }
      case "bfds/Input":
      case "bfds/TextArea": {
        if (!field || fields.has(field)) {
          throw Error("Missing or duplicate draft key");
        }
        fields.add(field);
        if (ctx.entry.drafts.get(field)?.path !== path) {
          ctx.entry.drafts.delete(field);
        }
        if (p.revision != null) revisions.set(field, p.revision);
        defaults.set(field, p.value ?? "");
        const props = {
          placeholder: p.placeholder,
          disabled: p.disabled,
          autoFocus: p.autoFocus,
          value: ctx.entry.drafts.get(field)?.value ?? p.value ?? "",
          onFocus: () => {
            ctx.entry.focus = field;
          },
          onChange: (
            e: React.ChangeEvent<HTMLInputElement | HTMLTextAreaElement>,
          ) => {
            const revision = ctx.entry.drafts.get(field)?.revision ??
              p.revision ?? view.version;
            ctx.entry.drafts.set(field, {
              value: e.target.value,
              revision,
              path,
            });
            ctx.redraw();
          },
          onKeyDown: (e: React.KeyboardEvent) => {
            if (
              e.key === "Enter" && !e.shiftKey && !e.nativeEvent.isComposing &&
              submit
            ) {
              e.preventDefault();
              if (!e.repeat) ctx.invoke(submit, field);
            }
          },
        };
        return (
          <div key={key} className="field" data-field={field}>
            {tag === "bfds/Input"
              ? <BfDsInput {...props} label={p.label} />
              : (
                <label>
                  {p.label}
                  <BfDsSimpleTextArea
                    {...props}
                    rows={1}
                    autoSize
                    maxRows={7}
                    aria-label={p.label || p.placeholder}
                  />
                </label>
              )}
            {p.revision != null && ctx.entry.drafts.has(field) &&
              p.revision !== ctx.entry.drafts.get(field)?.revision && (
              <div role="alert">
                This field changed. Current value: {p.value}
                <BfDsButton
                  variant="outline"
                  onClick={() => {
                    ctx.entry.drafts.delete(field);
                    ctx.redraw();
                  }}
                >
                  Use current value
                </BfDsButton>
              </div>
            )}
          </div>
        );
      }
      default:
        throw Error("Unsupported component");
    }
  }
  const content = render(view.tree, "");
  for (const key of ctx.entry.drafts.keys()) {
    if (!fields.has(key)) ctx.entry.drafts.delete(key);
  }
  for (const path of ctx.entry.expanded) {
    if (!disclosures.has(path)) ctx.entry.expanded.delete(path);
  }
  return {
    content: <Fragment>{content}</Fragment>,
    disclosures,
    revisions,
    defaults,
  };
}
