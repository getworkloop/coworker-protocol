// The embedding service binds these callbacks after authentication. The
// transaction must recheck room access, derive controls from CWR and commit
// any accepted action to the same journal before returning.
export type Projection = { version: string; controls: string[][] };
export type Invocation = {
  version: string;
  action: string;
  value: string;
  requestId: string;
};
export type ViewSession = {
  principal: string;
  device: string;
  graph: string;
  signal: AbortSignal;
  current(): boolean;
  transact(input?: Invocation): Promise<Projection>;
};

export class RoomViews {
  private waiting = new Map<string, { graph: string; finish(): void }>();

  private key(s: ViewSession, id: string) {
    if (!s.principal || !s.device || !s.graph || !id) {
      throw Error("Missing binding");
    }
    return JSON.stringify([s.graph, s.principal, s.device, id]);
  }

  private check(s: ViewSession) {
    if (!s.principal || !s.device || !s.graph) throw Error("Missing identity");
    s.signal.throwIfAborted();
    if (!s.current()) throw Error("Expired session");
  }

  private async transact(s: ViewSession, input?: Invocation) {
    this.check(s);
    const view = await s.transact(input);
    this.check(s);
    return view;
  }

  open(s: ViewSession) {
    return this.transact(s);
  }

  invoke(s: ViewSession, input: Invocation) {
    return this.transact(s, input);
  }

  // One signed long poll. Register before reading to avoid missing a commit.
  // No projection is cached or sent from the commit notification itself.
  async subscribe(s: ViewSession, id: string, version: string) {
    this.check(s);
    const key = this.key(s, id);
    const wake = Promise.withResolvers<void>();
    const finish = () => wake.resolve();
    this.waiting.get(key)?.finish();
    this.waiting.set(key, { graph: s.graph, finish });
    const timer = setTimeout(finish, 10000);
    s.signal.addEventListener("abort", finish, { once: true });
    try {
      const initial = await this.open(s);
      if (this.waiting.get(key)?.finish !== finish) return null;
      if (initial.version !== version) return initial;
      await wake.promise;
      this.check(s);
      if (this.waiting.get(key)?.finish !== finish) return null;
      const next = await this.open(s);
      return this.waiting.get(key)?.finish === finish ? next : null;
    } finally {
      clearTimeout(timer);
      s.signal.removeEventListener("abort", finish);
      if (this.waiting.get(key)?.finish === finish) this.waiting.delete(key);
    }
  }

  unsubscribe(s: ViewSession, id: string) {
    this.check(s);
    const key = this.key(s, id);
    this.waiting.get(key)?.finish();
    this.waiting.delete(key);
  }

  committed(graph: string) {
    for (const entry of this.waiting.values()) {
      if (entry.graph === graph) entry.finish();
    }
  }

  close() {
    for (const entry of this.waiting.values()) entry.finish();
    this.waiting.clear();
  }
}
