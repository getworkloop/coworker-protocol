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
  ) {}
  interrupt() {
    if (!this.cancellation) return false;
    this.send(this.cancellation);
    return true;
  }
  async deliver(
    [folder, room, source, , , instructions, messages, current, parent, model]:
      Delivery,
    progress: (text: string, activity?: unknown[]) => void,
    timing?: import("./latency.ts").MentionTiming,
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
      ]),
    );
    while (true) {
      const line = await this.output();
      if (!line) throw Error("Worker stopped");
      const [op, value, ...args] = JSON.parse(line);
      switch (op) {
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
