import { ContextMetrics } from "./context_metrics.ts";
import { actionInput, actionOutput } from "./action_refs.ts";
import { intentTools, refSchemas, RefTurn } from "./hosted_refs.ts";
import type { UuidRefs } from "./uuid_refs.ts";
import { printValue, readCall } from "./wire.ts";
import {
  checkpoint,
  commit,
  type IntentPositions,
  toolVersion,
} from "./codex_checkpoint.ts";
import type { Manifest } from "./attachments.ts";

type Fields = [string, string | number][];
export type DiscoveryPage = (
  | ["results", Fields[]]
  | ["conversation", Fields]
  | ["next", Fields | null]
)[];

type CoordinationReply =
  | ["permissions", string[]]
  | ["branch" | "renamed" | "archived" | "restored", number]
  | ["sent" | "pending" | "stopped", number, number]
  | ["answered", number, number, number, string, string];

// Codex reads coordination results in the same page format as discovery.
export function coordinationPage(reply: CoordinationReply): DiscoveryPage {
  const rows: Fields[] = [];
  if (reply[0] === "permissions") {
    for (const operation of reply[1]) rows.push([["operation", operation]]);
  } else if (reply.length === 2) {
    const row: Fields = [["conversation_id", reply[1]]];
    if (reply[0] !== "branch") row.push(["status", reply[0]]);
    rows.push(row);
  } else {
    const [status, conversation, message, linked, author, text] = reply;
    const row: Fields = [
      ["conversation_id", conversation],
      ["message_id", message],
    ];
    if (status === "answered") {
      row.push(["reply_message_id", linked]);
      row.push(["author", author]);
      row.push(["text", text]);
    } else if (status !== "sent") {
      row.push(["status", status]);
    } else {
      row.push([
        "status",
        "Posted without requesting work. Only a leading @coworker followed by a space starts work.",
      ]);
    }
    rows.push(row);
  }
  return [["results", rows], ["next", null]];
}

type Row = [string, string, string, unknown, unknown, number, Manifest];
export type Delivery = [
  string,
  number,
  number,
  string,
  string,
  string,
  Row[],
  Row?,
  Row?,
  (string | null)?,
  number?,
  ("upgrade" | "resume")?,
  string?,
  [
    string,
    "mention" | "schedule",
    [] | [number, string, number],
    string?,
    number?,
    [number, string, number, [number, string, string][]][]?,
    IntentPositions?,
  ]?,
];

export function checkpointKey(room: number, actor = "assistant") {
  if (!/^[a-z][a-z0-9_-]{0,63}$/.test(actor)) throw Error("Invalid coworker");
  return actor === "assistant" ? room : actor + "-" + room;
}

export function printable(a: unknown): a is string {
  return typeof a === "string" && a.length > 0 &&
    !/[\p{Cc}\p{Cs}]/u.test(a.replace(/[\t\n\r]/g, ""));
}
export function usableText(value: unknown) {
  return printable(value) && value.trim().length > 0;
}

// RBel has checked the thread and turn. Check the original JSON here because
// empty arrays, empty objects and null all become nil in the worker.
function toolArguments(
  line: string | undefined,
  name: string,
  call: unknown,
): Record<string, unknown> | undefined {
  if (!line || typeof call !== "string" || !call) return;
  const { method, params } = JSON.parse(line);
  if (
    method !== "item/tool/call" || params?.tool !== name ||
    params.callId !== call || params.namespace != null
  ) return;
  const args = params.arguments;
  if (!args || typeof args !== "object" || Array.isArray(args)) return;
  return args;
}

function actionArguments(
  name: string,
  args: Record<string, unknown>,
): [string | null, Record<string, unknown> | null] | undefined {
  const count = Object.keys(args).length;
  if (name === "cwr_list_actions" && count === 0) return [null, null];
  const { address, input } = args;
  if (
    name === "cwr_invoke_action" && count === 2 &&
    typeof address === "string" && input && typeof input === "object" &&
    !Array.isArray(input)
  ) return [address, input as Record<string, unknown>];
}

export const failureMessages = {
  interrupted: "The provider interrupted the turn.",
  authentication:
    "The provider rejected access. Ask the host operator to check sign-in.",
  usage_limit:
    "The provider reported a usage limit. Wait for capacity or ask the host operator for help.",
  context_limit:
    "This conversation exceeded the model’s context limit. Start a new conversation with a shorter summary.",
  overloaded: "The provider is busy. Try again later.",
  turn_failed: "The provider reported that the turn failed.",
  disconnected: "I lost the provider connection.",
  worker_stopped: "The reply worker stopped unexpectedly.",
  invalid_reply: "I couldn’t publish the final answer in this chat.",
  timeout: "I timed out waiting for a response.",
  unknown: "I couldn’t determine why the request stopped.",
};

export class DeliveryFailure extends Error {
  constructor(
    readonly code: keyof typeof failureMessages,
    readonly retryable = false,
  ) {
    super(code);
  }
}

type ActionHandler = (
  room: number,
  row: unknown[],
  call: unknown,
) => Promise<unknown[]>;

export class WorkerTransport {
  private cancellation?: string;
  constructor(
    private cwd: string,
    private writable: boolean,
    private send: (line: string) => void,
    private receive: () => Promise<string | null>,
    private input: (line: string) => void,
    private output: () => Promise<string | null>,
    private content: (hash: string) => string,
    private discover: (
      room: number,
      source: number,
      name: string,
      args: Record<string, unknown>,
      operation: "discover" | "coordinate",
    ) => Promise<DiscoveryPage | null>,
    private graph?: string,
    private publicBase?: string,
    private uuidRefs?: UuidRefs,
  ) {}
  private interrupted = false;
  interrupt() {
    this.interrupted = true;
    if (!this.cancellation) return false;
    this.send(this.cancellation);
    return true;
  }
  async deliver(
    delivery: Delivery,
    progress: (text: string, activity?: unknown[]) => void,
    timing?: import("./latency.ts").MentionTiming,
    actions?: ActionHandler,
    coordination = false,
  ) {
    const metrics = new ContextMetrics(delivery[11] === "upgrade");
    try {
      return await this.runDelivery(
        metrics,
        delivery,
        progress,
        timing,
        actions,
        coordination,
      );
    } finally {
      metrics.finish();
    }
  }

  private async runDelivery(
    metrics: ContextMetrics,
    [
      folder,
      room,
      source,
      ,
      ,
      instructions,
      messages,
      current,
      parent,
      model,
      version,
      mode,
      actor = "assistant",
      context,
    ]: Delivery,
    progress: (text: string, activity?: unknown[]) => void,
    timing?: import("./latency.ts").MentionTiming,
    actions?: ActionHandler,
    coordination = false,
  ) {
    this.cancellation = undefined;
    this.interrupted = false;
    const upgrade = mode === "upgrade";
    const cursor = checkpointKey(room, actor);
    const state = checkpoint(folder, cursor);
    const allowed = new Map<string, string>();
    for (const row of [...messages, current, parent]) {
      for (const [, type, , hash] of row?.[6] ?? []) allowed.set(hash, type);
    }
    const [title, trigger, parentInfo, summary, watched, chain, positions] =
      context ?? [];
    const [id, parentTitle, sourceId] = parentInfo ?? [];
    // The fallback graph digest identifies a room but cannot bind a link.
    const refs = (conversation: number, message?: number) =>
      this.publicBase && this.publicBase === this.graph
        ? {
          conversation_ref: this.publicBase + "/conversations/" + conversation,
          message_ref: message
            ? this.publicBase + "/messages/" + message
            : undefined,
        }
        : {};
    const uuid = this.uuidRefs;
    const intents = Boolean(
      uuid && coordination && Deno.env.get("TEAMWORKLOOP_INTENTS") === "1",
    );
    const turn = uuid ? new RefTurn(uuid) : undefined;
    const intent_chain = chain?.map(([n, title, revision, bullets]) => ({
      ...(uuid
        ? { conversation_ref: uuid.ref("conversations", n) }
        : { conversation_id: n }),
      title,
      revision,
      bullets: bullets.map(([id, section, text]) => ({ id, section, text })),
    }));
    const graph = uuid?.graphRef ?? this.graph;
    const prior = !upgrade && state?.intent?.graph === graph
      ? state?.intent
      : undefined;
    const intent = source && trigger && positions && graph
      ? {
        graph,
        positions: positions.map((row): [] | [number, number] =>
          row.length ? [row[0], row[1]] : []
        ),
      }
      : undefined;
    const events = [];
    if (intent && prior && positions) {
      for (const [index, [n, revision, editor]] of positions.entries()) {
        const [previous, acknowledged] = prior.positions[index] ?? [];
        // A different parent establishes a baseline, never an edit by the old parent.
        if (!n || n !== previous || revision === acknowledged) continue;
        events.push({
          type: "intent_changed",
          scope: index === 0 ? "local" : "parent",
          ...(uuid
            ? { conversation_ref: uuid.ref("conversations", n) }
            : { conversation_id: n, ...refs(n) }),
          revision,
          editor: editor || undefined,
        });
      }
    }
    const delivery = {
      uuid: Boolean(uuid),
      invocation: source && trigger
        ? uuid
          ? {
            events: events.length ? events : undefined,
            graph_ref: uuid.graphRef,
            actor_ref: current?.[0]
              ? uuid.ref("actors", current[0])
              : undefined,
            invocation_ref: uuid.ref("invocations", source),
            coworker: actor,
            coworker_ref: uuid.ref("coworkers", actor),
            conversation_ref: uuid.ref("conversations", room),
            watched_conversation_ref: watched
              ? uuid.ref("conversations", watched)
              : undefined,
            message_ref: uuid.ref("messages", source),
            title,
            trigger,
            summary: summary || undefined,
            intent_chain,
            parent_conversation_ref: id
              ? uuid.ref("conversations", id)
              : undefined,
            parent_title: id ? parentTitle : undefined,
            source_message_ref: id && sourceId
              ? uuid.ref("messages", sourceId)
              : undefined,
          }
          : {
            events: events.length ? events : undefined,
            graph: this.graph,
            coworker: actor,
            conversation_id: room,
            watched_conversation_id: watched || undefined,
            title,
            message_id: source,
            ...refs(room, source),
            trigger,
            summary: summary || undefined,
            intent_chain,
            parent: id
              ? {
                conversation_id: id,
                title: parentTitle,
                message_id: sourceId || undefined,
                ...refs(id, sourceId),
              }
              : undefined,
          }
        : undefined,
      checkpoint: state
        ? [state.id, state.through, state.protocol ?? "text", state.reply]
        : [],
      cwd: this.cwd,
      writable: this.writable,
      model: model ?? Deno.env.get("TEAMWORKLOOP_CODEX_MODEL") ?? "",
      room,
      source,
      instructions,
      actor,
      // Only the last reference advances the replay cursor. Earlier IDs
      // would each build a list of up to 65,535 cells in the worker.
      messages: messages.map((row, i) =>
        i === messages.length - 1 ? row : row.with(3, null)
      ),
      current: current ?? [],
      parent: parent ?? [],
      actions: Boolean(actions),
      coordination,
      upgrade,
    };
    this.input(printValue(delivery));
    let setupOnly = true;
    let providerLine: string | undefined;
    let actionText: string | undefined;
    while (true) {
      const line = await this.output();
      if (!line) throw new DeliveryFailure("worker_stopped");
      const [op, value, ...args] = readCall<[string, string, ...unknown[]]>(
        line,
      );
      switch (op) {
        case "coordinate":
        case "discover":
        case "action": {
          if (
            intentTools.includes(value) &&
            (!intents || op !== "discover" || source <= 0)
          ) {
            providerLine = undefined;
            this.input(printValue(null));
            break;
          }
          const fields = toolArguments(providerLine, value, args[0]);
          providerLine = undefined;
          // Only flat text and integer fields can cross this pipe without
          // losing the provider's original argument types.
          if (
            op === "coordinate" && (!coordination || source <= 0 ||
              !fields || !Object.values(fields).every((v) =>
                typeof v === "string" || Number.isSafeInteger(v)
              ))
          ) {
            this.input(printValue(null));
            break;
          }
          if (op === "discover" || op === "coordinate") {
            const request = fields && turn
              ? turn.fields(value, fields)
              : fields;
            const result = request
              ? await this.discover(room, source, value, request, op)
              : null;
            this.input(
              printValue(
                turn && request ? turn.page(value, request, result) : result,
              ),
            );
            break;
          }
          const raw = fields && actionArguments(value, fields);
          const request = raw && uuid
            ? actionInput(uuid, current![0], raw)
            : raw;
          const result = actions && source > 0 && version && request
            ? await actions(room, [source, version, ...request], args[0])
            : [400, "invalid-action-request"];
          // Let the worker acknowledge the actual status. Serialize the authorized
          // result once here so large contracts avoid a second RBel text walk.
          if (uuid || value === "cwr_list_actions") {
            const [status, body] = uuid && request
              ? actionOutput(uuid, current![0], request, result)
              : result;
            actionText = printValue([["status_code", status], [
              "result",
              body,
            ]]);
            this.input(printValue([status, null]));
          } else this.input(printValue(result));
          break;
        }
        case "failure":
          throw new DeliveryFailure(
            Object.hasOwn(failureMessages, value)
              ? value as keyof typeof failureMessages
              : "unknown",
          );
        case "write": {
          // Even an unacknowledged history injection can change a retained thread.
          if (setupOnly) {
            setupOnly = [
              "initialize",
              "initialized",
              "thread/start",
              "thread/resume",
            ]
              .includes(JSON.parse(value).method);
          }
          let outbound = turn ? refSchemas(value, intents) : value;
          if (actionText !== undefined) {
            const reply = JSON.parse(outbound);
            const item = reply.result?.contentItems?.[0];
            if (item?.type !== "inputText") {
              throw Error("Expected action acknowledgement");
            }
            item.text = actionText;
            actionText = undefined;
            outbound = JSON.stringify(reply);
          }
          if (!allowed.size) {
            this.send(outbound);
            metrics.write(outbound);
            timing?.observe("write", outbound);
            break;
          }
          const payload = JSON.parse(outbound, (key, item) => {
            if ((key !== "url" && key !== "image_url") || !item?.attachment) {
              return item;
            }
            const type = allowed.get(item.attachment);
            if (!type) throw Error("Unauthorized attachment");
            return "data:" + type + ";base64," + this.content(item.attachment);
          });
          const expanded = JSON.stringify(payload);
          this.send(expanded);
          metrics.write(expanded);
          timing?.observe("write", value);
          break;
        }
        case "read": {
          const response = await this.receive();
          if (!response) throw new DeliveryFailure("disconnected", setupOnly);
          metrics.read(response);
          timing?.observe("read", response);
          providerLine = response;
          this.input(response);
          break;
        }
        case "save": {
          const [through, protocol, reply] = args as [number, string, string?];
          if (reply !== undefined && !usableText(reply)) {
            throw new DeliveryFailure("invalid_reply");
          }
          if (
            upgrade && (this.interrupted || !state || value === state.id ||
              through !== source || !usableText(reply) || protocol !== "cwr")
          ) {
            throw Error("Incomplete thread upgrade");
          }
          commit(folder, cursor, {
            // Setup and silent history saves cannot acknowledge a request.
            intent:
              reply !== undefined && through === source && !this.interrupted
                ? intent
                : value === state?.id
                ? prior
                : undefined,
            id: value,
            through,
            protocol: protocol === "cwr" ? "cwr" : undefined,
            reply,
            tools: toolVersion(Boolean(actions), coordination, Boolean(uuid)),
          }, upgrade ? state : undefined);
          break;
        }
        case "interrupt":
          this.cancellation = value;
          break;
        case "progress":
          progress(value, Array.isArray(args[0]) ? args[0] : undefined);
          break;
        case "result":
          this.cancellation = undefined;
          return value;
        default:
          throw Error("Unknown worker operation");
      }
    }
  }
}
