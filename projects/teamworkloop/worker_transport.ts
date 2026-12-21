import { checkpoint, commit } from "./codex_checkpoint.ts";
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
];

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
  interrupt() {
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
    ]: Delivery,
    progress: (text: string, activity?: unknown[]) => void,
    timing?: import("./latency.ts").MentionTiming,
    actions?: (room: number, row: unknown[]) => Promise<unknown[]>,
  ) {
    this.cancellation = undefined;
    const state = checkpoint(folder, room);
    const allowed = new Map<string, string>();
    for (const row of [...messages, current, parent]) {
      for (const [, type, , hash] of row?.[6] ?? []) allowed.set(hash, type);
    }
    this.input(
      JSON.stringify([
        state
          ? [state.id, state.through, state.protocol ?? "text", state.reply]
          : [],
        this.cwd,
        this.writable,
        model ?? Deno.env.get("TEAMWORKLOOP_CODEX_MODEL") ?? "",
        room,
        source,
        instructions,
        messages,
        current ?? [],
        parent ?? [],
        Boolean(actions),
      ]),
    );
    while (true) {
      const line = await this.output();
      if (!line) throw Error("Worker stopped");
      const [op, value, ...args] = JSON.parse(line);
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
          this.input(JSON.stringify(result));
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
          this.input(JSON.stringify(result));
          break;
        }
        case "save": {
          const [through, protocol, reply] = args;
          if (reply !== undefined && !reply.trim()) throw Error("Empty reply");
          commit(folder, room, {
            id: value,
            through,
            protocol: protocol === "cwr" ? "cwr" : undefined,
            reply,
          });
          break;
        }
        case "interrupt":
          this.cancellation = value;
          break;
        case "progress":
          progress(value, args[0]);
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
