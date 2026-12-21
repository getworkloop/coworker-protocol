// Diagnostics are local to this host process. Never retain protocol payloads.
export class MentionTiming {
  readonly start = performance.now();
  readonly timer = setTimeout(() => this.log("waiting"), 10_000);
  pickupMs?: number;
  sentMs?: number;
  ackMs?: number;

  constructor(
    readonly thread: number,
    readonly source: number,
    readonly active: number,
    readonly busy: boolean,
  ) {}

  elapsed() {
    return Math.round(performance.now() - this.start);
  }

  // Observe only until the first turn/start exchange. A malformed line
  // remains the transport's responsibility.
  observe(direction: "write" | "read", line: string) {
    if (
      this.ackMs !== undefined ||
      (direction === "write") !== (this.sentMs === undefined)
    ) return;
    if (typeof line !== "string" || !line.includes("turn")) return;
    const at = this.elapsed();
    try {
      const rpc = JSON.parse(line);
      if (direction === "write" && rpc.method === "turn/start") {
        this.sentMs = at;
      }
      if (
        direction === "read" && rpc.id === "turn/start" && rpc.result?.turn?.id
      ) this.ackMs = at;
    } catch { /* Not a timing marker. */ }
  }

  log(outcome: "waiting" | "commentary" | "reply" | "failed" | "stopped") {
    const { thread, source, active, busy, pickupMs, sentMs, ackMs } = this;
    console.error(JSON.stringify({
      event: "mention-latency",
      time: new Date().toISOString(),
      thread,
      source,
      active,
      busy,
      pickupMs,
      sentMs,
      ackMs,
      elapsedMs: this.elapsed(),
      outcome,
    }));
  }
}
