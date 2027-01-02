import type { UuidRefs } from "./uuid_refs.ts";
import type { DiscoveryPage, DiscoveryRow as Row } from "./worker_transport.ts";

// Only the room's validated publicBase can supply this binding. The fallback
// invocation ID (certificate digest) is never a shareable name.
export function resolveFields(
  base: string | undefined,
  args: Record<string, unknown>,
) {
  const ref = args.ref;
  if (
    !base || Object.keys(args).length !== 1 || typeof ref !== "string" ||
    !ref.startsWith(base + "/")
  ) return;
  const match = /^(messages|conversations)\/([1-9][0-9]*)$/.exec(
    ref.slice(base.length + 1),
  );
  if (!match || !Number.isSafeInteger(Number(match[2]))) return;
  return {
    [match[1] === "messages" ? "message_id" : "conversation_id"]: Number(
      match[2],
    ),
  };
}

const paths = new Map([
  ["intent_id", "intents"],
  ["parent_id", "intents"],
  ["advance_id", "advances"],
  ["message_id", "messages"],
  ["conversation_id", "conversations"],
  ["source_message_id", "messages"],
  ["parent_conversation_id", "conversations"],
]);

// Decorate only authorized rows, never continuation positions.
export function bindPage(base: string | undefined, page: DiscoveryPage | null) {
  if (!base || !page) return page;
  for (const [kind, value] of page) {
    if (kind === "next") continue;
    for (const row of kind === "results" ? value : [value]) {
      for (const [key, id] of row) {
        const path = paths.get(key);
        if (
          path && typeof id === "number" && Number.isSafeInteger(id) && id > 0
        ) {
          row.push([key.slice(0, -3) + "_ref", base + "/" + path + "/" + id]);
        }
      }
    }
  }
  return page;
}

type Args = Record<string, unknown>;
const collections = new Map([
  ["intent_ref", "intents"],
  ["parent_ref", "intents"],
  ["conversation_ref", "conversations"],
  ["message_ref", "messages"],
  ["branch_ref", "conversations"],
  ["invocation_ref", "invocations"],
]);

// One definition for the advertised fields and the provider JSON check.
// Coordination grants, membership, replay and mention rules stay in CWR.
const tools = new Map<string, [string[], string[], string]>([
  ["cwr_create_intent", [
    ["text", "request_id"],
    ["parent_ref", "revision"],
    "Create a shared objective for this audience. For grouping supply parent_ref and its revision. Requires a direct graph owner request.",
  ]],
  ["cwr_link_intent", [
    ["intent_ref", "revision", "message_ref", "request_id"],
    [],
    "Record that this conversation advances the objective at revision, citing an earlier post here. Requires a direct graph owner request.",
  ]],
  ["cwr_trace_intent", [
    ["ref"],
    [],
    "Follow explicit links from an intent, conversation or message. Follow child intent_ref for contributions. Resolve message_ref for the cited post.",
  ]],
  ["cwr_list_conversations", [
    [],
    ["conversation_ref", "cursor"],
    "List readable conversations. Pass next fields to continue.",
  ]],
  ["cwr_search_conversations", [
    ["query"],
    ["conversation_ref", "message_ref", "offset", "cursor"],
    "Search earlier titles and messages for a case-sensitive literal. Cite a post with its message_ref. A conversation_ref opens the discussion only. Repeat query with next fields.",
  ]],
  ["cwr_browse_conversation", [
    ["conversation_ref"],
    ["message_ref", "offset", "cursor"],
    "Read excerpts starting at the optional message_ref. Cite message_ref. Pass next fields to continue.",
  ]],
  ["cwr_read_intent", [
    [],
    ["conversation_ref", "ancestors"],
    'Discover what this conversation is trying to achieve, who benefits, and which constraints and tradeoffs matter. Read current intent from the active conversation or conversation_ref. Set ancestors to a count (default 0) or "all" for the full chain. Results include the starting conversation and run root to leaf.',
  ]],
  ["cwr_navigate_conversation", [
    [],
    ["conversation_ref", "branch_ref", "cursor"],
    "Inspect this conversation or another and list direct branches. Pass next fields to continue. Use source_message_ref to read and cite the original post. Use conversation_ref for the discussion.",
  ]],
  ["cwr_resolve_ref", [
    ["ref"],
    [],
    "Read a copied message or conversation link or a configured graph name such as ~@/team/policy. Cite message_ref for a post, source_message_ref for a branch’s original post and conversation_ref for the discussion. Keep each returned ref unchanged.",
  ]],
  ["cwr_permissions", [
    ["conversation_ref"],
    [],
    "List effective grants for a readable conversation.",
  ]],
  ["cwr_create_branch", [
    ["conversation_ref", "message_ref", "text", "request_id"],
    [],
    "Create an empty branch from a visible message. Use a short public title (one line, up to 80 characters). Send separately to request work.",
  ]],
  ["cwr_rename_branch", [
    ["conversation_ref", "text", "request_id"],
    [],
    "Rename an open descendant branch. Use a public title in text (one line, up to 80 UTF-16 units).",
  ]],
  ["cwr_archive_branch", [
    ["conversation_ref", "request_id"],
    [],
    "Archive an idle descendant branch. History stays visible.",
  ]],
  ["cwr_restore_branch", [
    ["conversation_ref", "request_id"],
    [],
    "Reopen an archived descendant branch using its conversation_ref from navigation.",
  ]],
  ["cwr_send_message", [
    ["conversation_ref", "text", "request_id"],
    ["return_on", "coworker_ref"],
    "Post as yourself (up to 4096 characters). To request work in a descendant start with @coworker and a space. If supplied, coworker_ref must match the mention. Use return_on post for a pending invocation_ref or omit to wait. Only reply_message_ref confirms a reply. Your final answer is posted automatically. Send only authorized context.",
  ]],
  ["cwr_stop_invocation", [
    ["conversation_ref", "request_id"],
    ["invocation_ref", "message_ref"],
    "Stop visible pending work in a descendant and its visible delegates. Supply either invocation_ref or the source message_ref. Earlier effects remain.",
  ]],
]);

export const intentTools = [
  "cwr_create_intent",
  "cwr_link_intent",
  "cwr_trace_intent",
];
export function refSchemas(line: string, intents = false) {
  const request = JSON.parse(line);
  if (request.method !== "thread/start") return line;
  if (intents) {
    for (const name of intentTools) {
      request.params.dynamicTools.push({
        name,
        inputSchema: {
          type: "object",
          additionalProperties: false,
          properties: { revision: { type: "integer", minimum: 1 } },
        },
      });
    }
  }
  for (const tool of request.params.dynamicTools) {
    if (tool.name === "cwr_invoke_action") {
      tool.description =
        "Pass action_ref from cwr_list_actions as address and supply the advertised input object. Named action addresses also work.";
    }
    const spec = tools.get(tool.name);
    if (!spec) continue;
    const [required, optional, description] = spec;
    const schema = tool.inputSchema;
    tool.description = description +
      (required.includes("request_id")
        ? " Reuse request_id for retries only (1-64 letters, digits, _ or -)."
        : "");
    schema.required = required;
    schema.properties = Object.fromEntries(
      [...required, ...optional].map(
        (key) => [
          key,
          schema.properties[key] ?? { type: "string", minLength: 1 },
        ],
      ),
    );
  }
  return JSON.stringify(request);
}

// A delivery has exactly one graph, audience, responder and source. Keep
// continuation positions here so no cursor can cross those boundaries.
export class RefTurn {
  private positions = new Map<
    string,
    { name: string; query: unknown; fields: Args }
  >();
  constructor(private refs: UuidRefs) {}
  private lookup(collection: string, value: unknown) {
    if (typeof value !== "string") return;
    const id = this.refs.lookup(collection, value);
    return typeof id === "number" && Number.isSafeInteger(id) && id > 0
      ? id
      : undefined;
  }
  fields(name: string, args: Args): Args | undefined {
    const spec = tools.get(name);
    if (!spec) return;
    const [required, optional] = spec;
    if (required.some((k) => !Object.hasOwn(args, k))) return;
    if (
      name === "cwr_stop_invocation" &&
      (("invocation_ref" in args) === ("message_ref" in args))
    ) return;
    if (intentTools.includes(name)) {
      if (
        name === "cwr_create_intent" &&
        (("parent_ref" in args) !== ("revision" in args))
      ) return;
      if (
        "request_id" in args &&
        (typeof args.request_id !== "string" ||
          !/^[a-zA-Z0-9_-]{1,64}$/.test(args.request_id))
      ) return;
      if (
        "text" in args &&
        (typeof args.text !== "string" || !args.text.trim() ||
          Array.from(args.text).length > 512)
      ) return;
    }
    const fields: Args = {};
    for (const [key, value] of Object.entries(args)) {
      if (!required.includes(key) && !optional.includes(key)) return;
      if (key === "ancestors") {
        if (
          value !== "all" &&
          (typeof value !== "number" || !Number.isSafeInteger(value) ||
            value < 0)
        ) return;
        fields[key] = value;
        continue;
      }
      if (key === "offset" || key === "revision") {
        if (
          typeof value !== "number" || !Number.isSafeInteger(value) || value < 1
        ) return;
        fields[key] = value;
        continue;
      }
      if (typeof value !== "string" || !value) return;
      if (key === "query" && Array.from(value).length > 128) return;
      if (key === "coworker_ref") {
        const responder = this.refs.lookup("coworkers", value);
        if (
          typeof responder !== "string" || typeof args.text !== "string" ||
          /^\s*@([a-z][a-z0-9_-]{0,63})(?:\s|$)/u.exec(args.text)?.[1] !==
            responder
        ) return;
        continue;
      }
      if (key === "ref") {
        if (Object.keys(args).length !== 1) return;
        const ref = this.refs.expandName(value);
        if (name === "cwr_trace_intent") {
          const intent = this.lookup("intents", ref);
          if (intent) return { intent_id: intent };
        }
        const message = this.lookup("messages", ref);
        const room = this.lookup("conversations", ref);
        if (Boolean(message) === Boolean(room)) return;
        return message ? { message_id: message } : { conversation_id: room };
      }
      const collection = collections.get(key);
      if (collection) {
        const id = this.lookup(collection, value);
        if (!id) return;
        fields[
          key === "invocation_ref" ? "message_id" : key.slice(0, -4) + "_id"
        ] = id;
      } else if (key !== "cursor") fields[key] = value;
    }
    if (typeof args.cursor === "string") {
      const saved = this.positions.get(args.cursor);
      if (!saved || saved.name !== name || saved.query !== args.query) return;
      if (
        Object.entries(fields).some(([k, v]) =>
          k !== "query" && saved.fields[k] !== v
        )
      ) return;
      return { ...fields, ...saved.fields };
    }
    return fields;
  }
  page(
    name: string,
    fields: Args,
    page: DiscoveryPage | null,
  ): DiscoveryPage | null {
    if (!page) return null;
    const row = (input: Row) => {
      const result: Row = [];
      for (const [key, value] of input) {
        if (!key.endsWith("_id")) {
          result.push([key, value]);
          continue;
        }
        const collection = key === "reply_message_id"
          ? "messages"
          : paths.get(key);
        if (!collection || typeof value !== "number") {
          throw Error("Unknown host identity");
        }
        result.push([
          key.slice(0, -3) + "_ref",
          this.refs.ref(collection, value),
        ]);
      }
      const data = Object.fromEntries(input);
      if (name === "cwr_create_branch") {
        result.push([
          "parent_conversation_ref",
          this.refs.ref("conversations", fields.conversation_id as number),
        ], [
          "source_message_ref",
          this.refs.ref("messages", fields.message_id as number),
        ]);
      }
      if (
        (name === "cwr_send_message" || name === "cwr_stop_invocation") &&
        typeof data.message_id === "number" &&
        (data.status === "pending" || data.status === "stopped" ||
          data.reply_message_id)
      ) {
        result.push([
          "invocation_ref",
          this.refs.ref("invocations", data.message_id),
        ]);
      }
      return result;
    };
    return page.map(([kind, value]) => {
      if (kind === "results") return [kind, value.map(row)];
      if (kind === "conversation") return [kind, row(value)];
      if (!value) return [kind, null];
      const cursor = crypto.randomUUID();
      this.positions.set(cursor, {
        name,
        query: fields.query,
        fields: Object.fromEntries(value),
      });
      const next: Row = [["cursor", cursor]];
      if (name === "cwr_browse_conversation") {
        next.push([
          "conversation_ref",
          this.refs.ref("conversations", fields.conversation_id as number),
        ]);
      }
      return [kind, next];
    });
  }
}
