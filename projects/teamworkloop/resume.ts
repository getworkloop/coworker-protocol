// One instance per authenticated member per host process. A cursor denotes
// the boundary immediately before the next frame, including at eviction.
export class ReplayWindow {
  private frames: { before: string; line: string }[] = [];
  private size = 0;
  cursor: string = crypto.randomUUID();

  append(line: string) {
    this.frames.push({ before: this.cursor, line });
    this.cursor = crypto.randomUUID();
    this.size += line.length;
    while (this.frames.length > 256 || this.size > 1024 * 1024) {
      this.size -= this.frames.shift()!.line.length;
    }
  }

  since(cursor: string) {
    if (cursor === this.cursor) return [];
    const i = this.frames.findIndex((frame) => frame.before === cursor);
    return i < 0 ? null : this.frames.slice(i).map((frame) => frame.line);
  }
}

// Only plain Desktop v2 subscriptions may yield. A send, grant change,
// lifecycle event or any unknown input remains a strict ordering barrier.
const subscriptions = new Set([
  "subscribe-reads",
  "subscribe-schedules",
  "subscribe-stop",
  "subscribe-progress",
  "subscribe-observations",
  "subscribe-reactions",
  "subscribe-typing",
  "subscribe-attention",
]);

export function isSubscription(line: unknown) {
  return typeof line === "string" && line.length <= 32 &&
    subscriptions.has(line);
}

export class DesktopDispatch {
  // A subscription can yield at most once, even under sustained paging.
  #yielded = new WeakSet<unknown[]>();

  take(queue: unknown[][], ready: (peer: number) => boolean) {
    const limit = Math.min(queue.length, 32);
    for (let i = 0; i < limit; i++) {
      const row = queue[i];
      const [kind, peer, line] = row;
      if (kind !== "line" || typeof peer !== "number" || !ready(peer)) break;
      if (isSubscription(line) && !this.#yielded.has(row)) continue;
      if (
        i && typeof line === "string" && line.length === 71 &&
        /^history-page-v1 [ -~]{36} (?!000000000)[0-9]{18}$/.test(line)
      ) {
        const preceding = queue.slice(0, i);
        if (preceding.some((other) => other[1] === peer)) break;
        for (const other of preceding) this.#yielded.add(other);
        return queue.splice(i, 1)[0];
      }
      break;
    }
    return queue.shift()!;
  }
}
