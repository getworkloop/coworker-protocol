import { printData, printValue, readCall } from "./wire.ts";
import { checkpoint, commit, toolVersion } from "./codex_checkpoint.ts";
import type { Manifest } from "./attachments.ts";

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
      args: unknown,
    ) => Promise<unknown>,
  ) {}
  private interrupted = false;
  interrupt() {
    this.interrupted = true;
    if (!this.cancellation) return false;
    this.send(this.cancellation);
    return true;
  }
  async deliver(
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
    ]: Delivery,
    progress: (text: string, activity?: unknown[]) => void,
    timing?: import("./latency.ts").MentionTiming,
    actions?: (room: number, row: unknown[]) => Promise<unknown[]>,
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
    this.input(
      printValue({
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
        messages,
        current: current ?? [],
        parent: parent ?? [],
        actions: Boolean(actions),
        upgrade,
      }),
    );
    while (true) {
      const line = await this.output();
      if (!line) throw Error("Worker stopped");
      const [op, value, ...args] = readCall<[string, string, ...unknown[]]>(
        line,
      );
      switch (op) {
        case "action": {
          const [address, input, count] = args;
          const list = value === "cwr_list_actions" && count === 0;
          const invoke = value === "cwr_invoke_action" && count === 2 &&
            typeof address === "string" && input && typeof input === "object" &&
            !Array.isArray(input);
          const result = actions && source > 0 && version && (list || invoke)
            ? await actions(room, [source, version, address, input])
            : [400, "invalid-action-request"];
          this.input(printValue(result));
          break;
        }
        case "write": {
          if (!allowed.size) {
            this.send(value);
            timing?.observe("write", value);
            break;
          }
          const payload = JSON.parse(value, (key, item) => {
            if ((key !== "url" && key !== "image_url") || !item?.attachment) {
              return item;
            }
            const type = allowed.get(item.attachment);
            if (!type) throw Error("Unauthorized attachment");
            return "data:" + type + ";base64," + this.content(item.attachment);
          });
          this.send(JSON.stringify(payload));
          timing?.observe("write", value);
          break;
        }
        case "read": {
          const response = await this.receive();
          if (!response) throw Error("Provider disconnected");
          timing?.observe("read", response);
          this.input(response);
          break;
        }
        case "discover": {
          // Only the active delivery supplies the source and room.
          const result = await this.discover(room, source, value, args[0]);
          this.input(printData(result));
          break;
        }
        case "save": {
          const [through, protocol, reply] = args as [number, string, string?];
          if (reply !== undefined && !reply.trim()) throw Error("Empty reply");
          if (
            upgrade && (this.interrupted || !state || value === state.id ||
              through !== source || !usableText(reply) || protocol !== "cwr")
          ) {
            throw Error("Incomplete thread upgrade");
          }
          commit(folder, cursor, {
            id: value,
            through,
            protocol: protocol === "cwr" ? "cwr" : undefined,
            reply,
            tools: toolVersion(Boolean(actions)),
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
