import { createHash } from "node:crypto";

const bytes = (s: string) => new TextEncoder().encode(s).length;
const size = (items: unknown[]) =>
  items.reduce<number>((n, item) => n + bytes(JSON.stringify(item)), 0);

// Return exact serialized children. Quoted parentheses and escaped quotes
// are data. Never look for field names inside a message or tool result.
function children(list: string) {
  if (!list.startsWith("(") || !list.endsWith(")")) throw Error();
  const parts: string[] = [];
  let depth = 0, start = 0;
  for (
    const match of list.slice(1, -1).matchAll(
      /"(?:[^"\\]|\\.)*"|[()]|[^()"\s]+/g,
    )
  ) {
    if (!depth) start = match.index;
    if (match[0] === "(") depth++;
    if (match[0] === ")") depth--;
    if (!depth) {
      parts.push(list.slice(start + 1, match.index + 1 + match[0].length));
    }
  }
  if (depth) throw Error();
  return parts;
}

function shape(text: string, synthetic: boolean) {
  const fields = children(text);
  const messages = fields.find((f) => f.startsWith("(messages "));
  const invocation = fields.find((f) => f.startsWith('("invocation" '));
  // Hosted requests keep metadata inside invocation across delivery modes.
  // Hello Assistant places it beside the top-level messages list.
  const metadata = invocation
    ? children(children(invocation)[1])
    : synthetic
    ? fields.filter((f) => f !== messages)
    : [];
  const intent = metadata.find((f) =>
    f.startsWith('("intent_chain" ') || f.startsWith("(intent_chain ")
  );
  const history = messages ? children(children(messages)[1]).slice(0, -1) : [];
  return {
    metadata_bytes: metadata.reduce(
      (n, f) => n + (f === intent ? 0 : bytes(f)),
      0,
    ),
    intent_bytes: intent ? bytes(intent) : 0,
    embedded: history.reduce((n, m) => n + bytes(m), 0),
    digest: intent && createHash("sha256").update(intent).digest("hex"),
  };
}

type Prior = {
  depth?: number;
  digest?: string;
  fresh?: boolean;
  replay?: number;
  measured?: boolean;
};
// Only a bounded, process-local comparison. A cold resume has unknown depth.
const recent = new Map<string, Prior>();
function remember(thread: string, state: Prior) {
  recent.delete(thread);
  recent.set(thread, state);
  if (recent.size > 4096) recent.delete(recent.keys().next().value!);
}
const count = (n: unknown) =>
  typeof n === "number" && Number.isSafeInteger(n) && n >= 0 ? n : undefined;

export class ContextMetrics {
  private thread?: string;
  private turn?: string;
  private starting = false;
  private injected?: string;
  private replay = 0;
  private start = 0;
  private prior?: Prior;
  private pending?: Prior;
  private early = new Map<string, Record<string, unknown>>();
  private event: Record<string, unknown> = {};
  constructor(
    private replacement = false,
    private emit = (line: string) => console.error(line),
  ) {}

  write(line: string) {
    try {
      if (
        this.turn || !line.includes("thread/") && !line.includes("turn/start")
      ) return;
      const { method, params: p } = JSON.parse(line);
      if (method === "thread/start") this.starting = true;
      if (method === "thread/inject_items") {
        this.thread = p.threadId;
        const [call, result] = p.items;
        if (
          p.items.length === 2 && call?.type === "function_call" &&
          call.name === "cwr_deliver" &&
          call.call_id && call.call_id === result?.call_id &&
          result.type === "function_call_output" &&
          typeof result.output === "string"
        ) {
          this.injected = result.output;
        } else this.replay = size(p.items);
      }
      if (method !== "turn/start") return;
      this.start = performance.now();
      const synthetic = this.thread === p.threadId &&
        this.injected !== undefined && p.input.length === 0;
      this.thread = p.threadId;
      this.prior = recent.get(p.threadId);
      const fresh = this.prior?.fresh;
      const replay = this.prior?.replay ?? 0;
      const depth = fresh
        ? 1
        : this.prior?.depth
        ? this.prior.depth + 1
        : undefined;
      this.pending = { depth };
      const text = synthetic
        ? this.injected
        : p.input[0]?.type === "text"
        ? p.input[0].text
        : undefined;
      this.event = {
        event: "cwr_context",
        delivery_mode: synthetic
          ? "cwr_deliver"
          : text !== undefined
          ? "turn_start_text"
          : "unknown",
        thread_state: fresh
          ? (this.replacement ? "replacement" : "new")
          : "continuing",
        turn_depth: depth,
        request_bytes: synthetic ? bytes(text!) : size(p.input),
        replay_bytes: replay,
        outcome: "unknown",
      };
      if (typeof text !== "string") return;
      const { digest, embedded, metadata_bytes, intent_bytes } = shape(
        text,
        synthetic,
      );
      this.pending.digest = digest;
      this.pending.measured = true;
      Object.assign(this.event, {
        metadata_bytes,
        intent_bytes,
        replay_bytes: replay + embedded,
        repeated_intent_bytes: !intent_bytes || fresh
          ? 0
          : !this.prior?.measured
          ? undefined
          : this.prior.digest === digest
          ? intent_bytes
          : 0,
      });
    } catch { /* Observation cannot reject a delivery. */ }
  }

  read(line: string) {
    try {
      if (!this.pending && !this.starting && !this.replay) return;
      const { method, params: p, id, result } = JSON.parse(line);
      // History-only deliveries can open a thread or add several batches
      // before another worker handles the next mention.
      if (
        id === "thread/start" && this.starting &&
        typeof result?.thread?.id === "string"
      ) {
        this.starting = false;
        remember(result.thread.id, { fresh: true });
      }
      if (
        id === "thread/inject_items" && this.replay && this.thread && result
      ) {
        const prior = recent.get(this.thread);
        remember(this.thread, {
          ...prior,
          replay: (prior?.replay ?? 0) + this.replay,
        });
        this.replay = 0;
      }
      if (!this.pending) return;
      if (
        id === "turn/start" && typeof result?.turn?.id === "string" &&
        result.turn.id && !this.turn
      ) {
        this.turn = result.turn.id;
        remember(this.thread!, this.pending);
        Object.assign(this.event, this.early.get(this.turn!));
        this.early.clear();
        if (this.event.elapsed_ms !== undefined) this.finish();
        return;
      }
      if (p?.threadId !== this.thread) return;
      const key = method === "turn/completed" ? p.turn?.id : p.turnId;
      if (!key || this.turn && key !== this.turn) return;
      const fields = this.turn ? this.event : this.early.get(key) ?? {};
      if (method === "thread/tokenUsage/updated") {
        const last = p.tokenUsage?.last;
        fields.last_input_tokens = count(last?.inputTokens);
        fields.last_cached_tokens = count(last?.cachedInputTokens);
        fields.last_output_tokens = count(last?.outputTokens);
        fields.last_reasoning_tokens = count(last?.reasoningOutputTokens);
        fields.last_total_tokens = count(last?.totalTokens);
        fields.last_cache_write_tokens = count(last?.cacheWriteInputTokens);
        fields.model_context_window = count(p.tokenUsage?.modelContextWindow);
      } else if (
        method === "item/completed" && p.item?.type === "contextCompaction"
      ) {
        fields.compaction_observed = 1;
      } else if (method === "turn/completed") {
        fields.outcome =
          ["completed", "interrupted", "failed"].includes(p.turn.status)
            ? p.turn.status
            : "unknown";
        fields.elapsed_ms = Math.round(performance.now() - this.start);
      } else return;
      if (!this.turn && this.early.size < 32) this.early.set(key, fields);
      else if (this.turn && method === "turn/completed") this.finish();
    } catch { /* Ignore malformed or unrelated notices. */ }
  }

  get finished() {
    return !!this.turn && !this.pending;
  }

  finish() {
    if (!this.turn || !this.pending) return;
    this.pending = undefined;
    try {
      const sha = Deno.env.get("TEAMWORKLOOP_HOST_BUILD_SHA");
      if (sha && /^[a-f0-9]{40}$/.test(sha)) this.event.hostBuildSha = sha;
      const slot = Deno.env.get("TEAMWORKLOOP_GRAPH_SLOT");
      if (slot && /^\d+$/.test(slot)) {
        this.event.graphSlot = count(Number(slot));
      }
    } catch { /* Local hosts may deny environment access. */ }
    const event = this.event;
    queueMicrotask(() => {
      try {
        this.emit(JSON.stringify(event));
      } catch { /* Best effort. */ }
    });
  }
}
