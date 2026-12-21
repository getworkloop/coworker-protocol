import { data, type Form, head, printData, readForm } from "./wire.ts";

type Fields = Record<string, unknown>;

function named(name: string, fields: Fields) {
  const pairs = Object.entries(fields).filter(([, v]) => v !== undefined).map((
    [k, v],
  ) =>
    " (" + k + " " + (typeof v === "number" && Number.isSafeInteger(v)
      ? String(v)
      : printData(v)) +
    ")"
  );
  return "(" + name + pairs.join("") + ")";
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

// Normalize the request for the same checks and graph operations as desktop-v2.
export function readRequest(line: string): string | unknown[] {
  const form = readForm(line);
  if (!Array.isArray(form)) throw Error("Expected request");
  const kind = head(form);
  if (
    form.length === 1 &&
    [
      "list-coworkers",
      "subscribe-reads",
      "subscribe-progress",
      "subscribe-stop",
      "subscribe-typing",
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
      const value = result[key];
      if (
        key === "files"
          ? Array.isArray(value)
          : key === "reason"
          ? value === null || typeof value === "string"
          : ["title", "name", "text"].includes(key)
          ? typeof value === "string"
          : Number.isSafeInteger(value)
      ) continue;
      throw Error("Invalid " + key);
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
      return [
        id,
        op === "stop" ? "stop" : "read",
        f.conversation,
        op,
        f.message,
      ];
    }
    case "send-message": {
      const f = fields("conversation", "text", "files");
      return [id, f.text, f.conversation, ...("files" in f ? [f.files] : [])];
    }
    case "read-file": {
      const f = fields("conversation", "message", "index");
      return [id, "file", f.conversation, "file", f.message, f.index];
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
  coworkers: ["members"],
  "coworker-created": ["id", "ref"],
  "coworker-edited": ["id", "ref"],
  observations: ["id", "version", "message", "readers", "grades"],
  observed: ["id", "grade"],
  "observation-error": ["id", "reason"],
};
export function printEvent([kind, ...values]: any[]): string {
  const keys = events[kind];
  if (!keys || keys.length < values.length) {
    throw Error("Unexpected graph event " + kind);
  }
  if (kind === "coworker-created" || kind === "coworker-edited") {
    values[1] = values[1].ref;
  }
  return named(kind, Object.fromEntries(values.map((v, i) => [keys[i], v])));
}
export function readEvent(line: string): any[] {
  const form = readForm(line);
  const kind = head(form);
  if (!Object.hasOwn(events, kind)) throw Error("Unknown graph event");
  const keys = events[kind], fields = unpack(form, keys);
  const result = keys.map((k) => fields[k]);
  while (result.length && result.at(-1) === undefined) result.pop();
  if (kind === "coworker-created" || kind === "coworker-edited") {
    result[1] = { ref: result[1] };
  }
  return [kind, ...result];
}
