// The room serializes requests. Only one RPC or turn is outstanding.
type Message = [string, string, string, [string, string, number]];
export type Mention = [number, number, string, string, string, Message[]];

export class Codex {
  private threads = new Map<number, { id: string; through: number }>();
  private serial = 0;
  constructor(
    private send: (line: string) => void,
    private read: (ms: number) => Promise<string | null>,
  ) {}
  async answer(
    [room, source, author, question, instructions, history]: Mention,
  ) {
    const deadline = Date.now() + 300000;
    const write = (value: unknown) => this.send(JSON.stringify(value));
    const next = async () => {
      const remaining = deadline - Date.now();
      if (remaining <= 0) throw Error("Codex timeout");
      const line = await this.read(remaining);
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
    let thread = this.threads.get(room);
    if (!thread) {
      const result = await rpc("thread/start", {
        developerInstructions: instructions,
        ephemeral: true,
        sandbox: "read-only",
        approvalPolicy: "never",
        model: Deno.env.get("TEAMWORKLOOP_CODEX_MODEL"),
      });
      thread = { id: result.thread.id, through: 0 };
      this.threads.set(room, thread);
    }
    const { id: threadId, through } = thread;
    // Replay only shared messages up to this mention. Codex already saw its own replies.
    const messages = history.filter(([who, , , ref]) =>
      ref[2] > through && ref[2] < source && (!through || who !== "assistant")
    )
      .map(([author, text]) => ({ author, text }));
    const text = JSON.stringify({
      history: messages,
      current: { author, text: question },
    });
    const { turn } = await rpc("turn/start", {
      threadId,
      input: [{ type: "text", text }],
    });
    let answer = "";
    while (true) {
      const { method, params } = await next();
      if (params?.threadId !== threadId) continue;
      if (
        method === "item/completed" && params.turnId === turn.id &&
        params.item.type === "agentMessage" &&
        params.item.phase !== "commentary"
      ) answer = params.item.text;
      if (method === "turn/completed" && params.turn.id === turn.id) {
        if (params.turn.status !== "completed" || !answer.trim()) {
          throw Error("No Codex reply");
        }
        thread.through = source;
        return answer;
      }
    }
  }
}
