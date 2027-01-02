import { data, type Form, head, printData, readForm } from "./wire.ts";

type Fields = Record<string, unknown>;

function named(name: string, fields: Fields) {
  let result = "(" + name;
  for (const [key, value] of Object.entries(fields)) {
    if (value === undefined) continue;
    const encoded = Number.isSafeInteger(value)
      ? String(value)
      : printData(value);
    result += " (" + key + " " + encoded + ")";
  }
  return result + ")";
}

export function request(id: string, operation: string, fields: Fields) {
  return "(request " + printData(id) + " " + named(operation, fields) + ")";
}

function unpack(
  form: Form,
  allowed: string[],
  references: string[] = [],
): Fields {
  if (!Array.isArray(form)) throw Error("Expected fields");
  const result: Fields = Object.create(null);
  for (const pair of form.slice(1)) {
    const key = head(pair);
    if (
      !Array.isArray(pair) || pair.length !== 2 || !allowed.includes(key) ||
      key in result
    ) throw Error("Unexpected field");
    const value = pair[1];
    if (references.includes(key)) {
      if (typeof value === "symbol") result[key] = value.description;
      else if (typeof value === "string") result[key] = value;
      else if (typeof value === "boolean" || value === null) {
        result[key] = printData(value);
      } else throw Error("Expected coworker reference");
    } else result[key] = data(value);
  }
  return result;
}

function validField(key: string, value: unknown) {
  switch (key) {
    case "bullets":
    case "files":
      return Array.isArray(value);
    case "reason":
      return value === null || typeof value === "string";
    case "summary":
    case "title":
    case "name":
    case "emoji":
    case "operation":
    case "text":
      return typeof value === "string";
    default:
      return Number.isSafeInteger(value);
  }
}

export type MessageRequest = {
  operation: "read-through" | "stop";
  receipt: string;
  conversation: number;
  message: number;
};

// A message reference has the same meaning in both operations. Preserve its
// field names through the host instead of filling a Desktop text slot.
export function readRequest(line: string): string | unknown[] | MessageRequest {
  const form = readForm(line);
  if (!Array.isArray(form)) throw Error("Expected request");
  const kind = head(form);
  if (kind === "list-coworkers" && form.length === 1) return "(list-coworkers)";
  if (
    form.length === 1 &&
    [
      "subscribe-reads",
      "subscribe-progress",
      "subscribe-stop",
      "subscribe-typing",
      "subscribe-reactions",
      "subscribe-observations",
      "subscribe-intents",
    ].includes(kind)
  ) return kind;
  if (kind === "typing") {
    const f = unpack(form, ["conversation", "active"]);
    if (
      !Number.isSafeInteger(f.conversation) || typeof f.active !== "boolean"
    ) throw Error("Invalid typing event");
    return ["typing", f.conversation, f.active];
  }
  if (kind !== "request" || form.length !== 3 || typeof form[1] !== "string") {
    throw Error("Expected request and ID");
  }
  const [, id, body] = form;
  const op = head(body);
  const fields = (...keys: string[]) => {
    const result = unpack(body, keys);
    for (const key of keys) {
      if (!(key in result) && ["files", "reason", "source"].includes(key)) {
        continue;
      }
      if (!validField(key, result[key])) throw Error("Invalid " + key);
    }
    return result;
  };
  switch (op) {
    case "create-channel":
      return [id, fields("name").name, 1, op, 0];
    case "create-branch": {
      const f = fields("parent", "title", "source");
      return [id, f.title, f.parent, "create", f.source ?? 0];
    }
    case "read-intent-chain":
      return [id, "govern", [fields("conversation").conversation, 0, 0, 0, ""]];
    case "preview-move":
    case "move-conversation": {
      const commit = op === "move-conversation";
      const f = fields(
        "conversation",
        "from",
        "to",
        ...(commit ? ["checkpoint", "reason"] : []),
      );
      if (commit && (!(Number(f.checkpoint) > 0) || !f.reason)) {
        throw Error("Missing move confirmation");
      }
      return [id, "govern", [
        f.conversation,
        f.from,
        f.to,
        f.checkpoint ?? 0,
        f.reason ?? "",
      ]];
    }
    case "read-conversation-intent":
    case "set-conversation-intent": {
      const edit = op === "set-conversation-intent";
      const f = fields(
        "conversation",
        "revision",
        ...(edit ? ["bullets"] : []),
      );
      return [
        id,
        "conversation-intent",
        edit
          ? [f.conversation, f.revision, f.bullets]
          : [f.conversation, f.revision],
      ];
    }
    case "read-conversation-metadata":
      return [id, "conversation-metadata", [
        fields("conversation").conversation,
      ]];
    case "set-conversation-summary": {
      const f = fields("conversation", "summary", "revision");
      return [id, "conversation-metadata", [
        f.conversation,
        f.summary,
        f.revision,
      ]];
    }
    case "rename": {
      const f = fields("conversation", "title");
      return [id, f.title, f.conversation, op, 0];
    }
    case "archive":
    case "restore":
      return [id, op, fields("conversation").conversation, op, 0];
    case "stop":
    case "read-through": {
      const f = fields("conversation", "message");
      return {
        operation: op,
        receipt: id,
        conversation: f.conversation as number,
        message: f.message as number,
      };
    }
    case "send-message": {
      const f = fields("conversation", "text", "files");
      return [id, f.text, f.conversation, ...("files" in f ? [f.files] : [])];
    }
    case "read-file": {
      const f = fields("conversation", "message", "index");
      return [id, "file", f.conversation, "file", f.message, f.index];
    }
    case "invite-coworker": {
      const f = unpack(body, ["name", "conversation"], ["name"]);
      if (
        typeof f.name !== "string" ||
        !validField("conversation", f.conversation)
      ) {
        throw Error("Expected coworker and conversation");
      }
      return [id, op, f.name, f.conversation];
    }
    case "duplicate-coworker": {
      const f = unpack(body, ["from", "name"], ["from", "name"]);
      if (typeof f.name !== "string" || typeof f.from !== "string") {
        throw Error("Expected coworker names");
      }
      return [id, op, f.name, f.from];
    }
    case "edit-coworker": {
      const { name, ...changes } = unpack(body, [
        "name",
        "instructions",
        "default",
        "model",
      ], ["name", "default"]);
      if (typeof name !== "string") throw Error("Expected coworker name");
      return [id, op, name, changes];
    }
    case "read-reactions": {
      const f = fields("conversation", "message");
      return [id, "reactions", [f.conversation, f.message]];
    }
    case "react": {
      const f = fields("conversation", "message", "operation", "emoji");
      return [id, "reactions", [
        f.conversation,
        f.message,
        f.operation,
        f.emoji,
      ]];
    }
    case "read-observations": {
      const f = fields("conversation", "message");
      return [id, "observations", [f.conversation, f.message]];
    }
    case "observe": {
      const f = fields("conversation", "message", "version", "score", "reason");
      return [id, "observations", [
        f.conversation,
        f.message,
        f.version,
        f.score,
        f.reason ?? null,
      ]];
    }
    default:
      throw Error("Unknown graph operation");
  }
}

const events: Record<string, string[]> = {
  "desktop-v2": [
    "member",
    "people",
    "enabled",
    "progress",
    "stop",
    "channels",
    "reads",
    "files",
    "capabilities",
    "typing",
  ],
  "observations-v1": ["member"],
  "govern": ["id", "plan"],
  "govern-error": ["id", "reason"],
  "conversation-intent": [
    "id",
    "conversation",
    "revision",
    "editor",
    "bullets",
  ],
  "conversation-intent-error": ["id", "reason"],
  "conversation-metadata": [
    "id",
    "conversation",
    "title",
    "parent",
    "source",
    "summary",
    "revision",
    "editor",
    "canEdit",
  ],
  "conversation-metadata-error": ["id", "reason"],
  conversation: ["row", "id"],
  message: [
    "ref",
    "author",
    "text",
    "source",
    "id",
    "conversation",
    "posted",
    "files",
    "work",
    "scheduled-by",
  ],
  ready: [],
  "stops-ready": [],
  stopped: ["conversation", "message"],
  pending: ["conversation", "message"],
  "stop-result": ["id", "status"],
  "read-position": ["conversation", "message", "id", "reason"],
  progress: ["conversation", "message", "text", "activity"],
  typing: ["conversation", "member", "active"],
  file: ["id", "content"],
  conflict: ["id", "reason"],
  replay: ["id", "ref"],
  "coworker-invited": ["id", "ref", "conversation"],
  "coworker-created": ["id", "ref"],
  "coworker-edited": ["id", "ref"],
  intent_changed: ["position"],
  "reaction-state": ["conversation", "message", "entries"],
  reactions: ["id", "entries"],
  reacted: ["id", "checkpoint"],
  "reaction-error": ["id", "reason"],
  "observation-unavailable": ["conversation", "message"],
  "observation-changed": ["conversation", "message"],
  observations: ["id", "version", "message", "readers", "grades"],
  observed: ["id", "grade"],
  "observation-error": ["id", "reason"],
};
export function printEvent([kind, ...values]: unknown[]): string {
  if (typeof kind !== "string") throw Error("Invalid event name");
  // The Desktop version has no field in the original RBel message form.
  if (kind === "message" && values.length >= 10) {
    values.splice(9, 1);
    if (values.at(-1) == null) values.pop();
  }
  const keys = events[kind];
  if (!keys || keys.length < values.length) {
    throw Error("Unexpected graph event " + kind);
  }
  if (kind === "coworker-created" || kind === "coworker-edited") {
    values[1] = (values[1] as { ref: string }).ref;
  }
  return named(kind, Object.fromEntries(values.map((v, i) => [keys[i], v])));
}
export function readEvent(line: string): unknown[] {
  const form = readForm(line);
  const kind = head(form);
  // Both protocols use the roster already printed by the RBel host.
  if (kind === "coworkers" && Array.isArray(form)) {
    const members = form.slice(1).map((record) => {
      if (!Array.isArray(record) || record.length !== 2) {
        throw Error("Expected coworker");
      }
      const [ref, actions] = record;
      if (
        head(ref) !== "ref" || head(actions) !== "actions" ||
        !Array.isArray(ref) || !Array.isArray(actions) ||
        typeof ref[1] !== "string"
      ) {
        throw Error("Invalid coworker");
      }
      const names = actions[1];
      if (typeof names === "symbol" && names.description === "nil") {
        return { ref: ref[1], actions: [] };
      }
      if (!Array.isArray(names) || !names.every((v) => typeof v === "string")) {
        throw Error("Invalid actions");
      }
      return { ref: ref[1], actions: names };
    });
    return [kind, members];
  }
  if (!Object.hasOwn(events, kind)) throw Error("Unknown graph event");
  const keys = events[kind], fields = unpack(form, keys);
  const result = keys.map((k) => fields[k]);
  while (result.length && result.at(-1) === undefined) result.pop();
  if (kind === "coworker-created" || kind === "coworker-edited") {
    result[1] = { ref: result[1] };
  }
  return [kind, ...result];
}
