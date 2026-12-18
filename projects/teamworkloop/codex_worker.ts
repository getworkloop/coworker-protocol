// Each worker handles one conversation at a time. Only one RPC or turn is outstanding.
import type { Manifest } from "./attachments.ts";
type Message = [
  string,
  string,
  string,
  [string, string, number],
  unknown,
  number,
  Manifest,
];
export type Delivery = [
  string,
  number,
  number,
  string,
  string,
  string,
  Message[],
  Message?,
  Message?,
];
type Thread = { id: string; through: number; reply?: string };

// Keep the cursor with the room. Codex owns the transcript.
function path(folder: string, room: number) {
  return folder + "/codex-" + room + ".json";
}
export function checkpoint(folder: string, room: number): Thread | undefined {
  try {
    return JSON.parse(Deno.readTextFileSync(path(folder, room)));
  } catch (e) {
    if (!(e instanceof Deno.errors.NotFound)) throw e;
  }
}
function commit(folder: string, room: number, state: Thread) {
  const file = path(folder, room);
  Deno.writeTextFileSync(file + ".tmp", JSON.stringify(state));
  Deno.renameSync(file + ".tmp", file);
}

export class Codex {
  private loaded = new Set<string>();
  private serial = 0;
  constructor(
    private cwd: string,
    private writable: boolean,
    private send: (line: string) => void,
    private read: (ms: number) => Promise<string | null>,
    private content: (hash: string) => string,
  ) {}
  private turn?: { threadId: string; turnId: string };
  interrupt() {
    if (!this.turn) return false;
    this.send(
      JSON.stringify({
        id: ++this.serial,
        method: "turn/interrupt",
        params: this.turn,
      }),
    );
    return true;
  }
  async deliver(
    [
      folder,
      room,
      source,
      author,
      question,
      instructions,
      messages,
      current,
      parent,
    ]: Delivery,
    progress: (text: string) => void = () => {},
  ) {
    const write = (value: unknown) => this.send(JSON.stringify(value));
    const next = async () => {
      // Active turns have no wall-clock limit. Recover a silent provider.
      const line = await this.read(30 * 60 * 1000);
      if (!line) throw Error("Codex disconnected");
      const event = JSON.parse(line);
      if (event.method && event.id != null) {
        throw Error("Interactive request unsupported");
      }
      return event;
    };
    const rpc = async (method: string, params: unknown) => {
      const id = ++this.serial;
      write({ id, method, params });
      while (true) {
        const event = await next();
        if (event.id !== id) continue;
        if (event.error) throw Error(method + " failed");
        return event.result;
      }
    };
    if (!this.serial) {
      await rpc("initialize", {
        clientInfo: { name: "teamworkloop", version: "1.0.0" },
      });
      write({ method: "initialized" });
    }
    let thread = checkpoint(folder, room);
    if (source && thread?.through === source && thread.reply) {
      return thread.reply;
    }
    if (!thread || !this.loaded.has(thread.id)) {
      const options = {
        developerInstructions: instructions,
        sandbox: this.writable ? "workspace-write" : "read-only",
        config: this.writable
          ? {
            "sandbox_workspace_write.exclude_slash_tmp": true,
            "sandbox_workspace_write.exclude_tmpdir_env_var": true,
          }
          : undefined,
        approvalPolicy: "never",
        model: Deno.env.get("TEAMWORKLOOP_CODEX_MODEL"),
        cwd: this.cwd,
      };
      const result = thread
        ? await rpc("thread/resume", { ...options, threadId: thread.id })
        : await rpc("thread/start", { ...options, ephemeral: false });
      if (thread && result.thread.id !== thread.id) {
        throw Error("Wrong Codex thread");
      }
      thread ??= { id: result.thread.id, through: 0 };
      this.loaded.add(thread.id);
    }
    const threadId = thread.id;
    const images = (row?: Message) =>
      (row?.[6] ?? []).flatMap(([, type, , hash]) =>
        ["image/png", "image/jpeg", "image/webp", "image/gif"].includes(type)
          ? ["data:" + type + ";base64," + this.content(hash)]
          : []
      );
    if (messages.length || parent?.[6]?.length) {
      const items = [...(parent?.[6]?.length ? [parent] : []), ...messages]
        .filter(([who]) => who !== "assistant").map((
          row,
        ) => ({
          type: "message",
          role: "user",
          content: [
            {
              type: "input_text",
              text: JSON.stringify({ author: row[0], text: row[1] }),
            },
            ...images(row).map((image_url) => ({
              type: "input_image",
              image_url,
            })),
          ],
        }));
      if (items.length) await rpc("thread/inject_items", { threadId, items });
      if (messages.length) {
        commit(folder, room, {
          id: threadId,
          through: messages[messages.length - 1][3][2],
        });
      }
    }
    if (!source) return "";
    const text = JSON.stringify({ author, text: question });
    const { turn } = await rpc("turn/start", {
      threadId,
      input: [
        { type: "text", text },
        ...images(current).map((url) => ({ type: "image", url })),
      ],
    });
    this.turn = { threadId, turnId: turn.id };
    let answer = "";
    while (true) {
      const { method, params } = await next();
      if (params?.threadId !== threadId) continue;
      if (
        method === "item/completed" && params.turnId === turn.id &&
        params.item.type === "agentMessage"
      ) {
        if (params.item.phase === "commentary") progress(params.item.text);
        else answer = params.item.text;
      }
      if (method === "turn/completed" && params.turn.id === turn.id) {
        this.turn = undefined;
        if (params.turn.status !== "completed" || !answer.trim()) {
          throw Error("No Codex reply");
        }
        commit(folder, room, { id: threadId, through: source, reply: answer });
        return answer;
      }
    }
  }
}
