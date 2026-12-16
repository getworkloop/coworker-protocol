import {
  type AsyncRBel,
  type Capability,
  RBel,
} from "../../../rbel/integrations/typescript/mod.ts";

type Ref<K extends string> = readonly [
  graph: string,
  kind: K,
  checkpoint: number,
];
export type ConversationRef = Ref<"conversation">;
export type MessageRef = Ref<"message">;
export interface Message {
  readonly ref: MessageRef;
  readonly conversationRef: ConversationRef;
  readonly authorRef: string;
  readonly text: string;
  readonly occurredAt?: number;
  readonly replyToMessageRef: MessageRef | null;
}
export interface Receipt {
  readonly conversationRef: ConversationRef;
  readonly messageRef: MessageRef;
  readonly message: Message;
  readonly completion: Promise<Message>;
}
export interface Conversation {
  readonly ref: ConversationRef;
  readMessages(): Promise<readonly Message[]>;
  sendMessage(
    text: string,
    requestId?: string,
    metadata?: string,
  ): Promise<Receipt>;
  events(): ReadableStream<Message>;
}
export interface Options {
  logRevision?: string;
  paused?: boolean;
  sources: ReadonlyMap<string, string>;
  capabilities?: Readonly<Record<string, Capability>>;
}

// Project only resources the pack's session can read. Symbols cross as names.
// RBel nil and the empty string share a representation, so absent links use [].
const pageSize = 32;
const projection = `(do
  (def ts-cwr/ref (r) (list 'array (symbol-to-text (first r)) (symbol-to-text (second r)) (third r)))
  (def ts-cwr/refs (session thread)
    (record/get (cwr/read--resource session thread) 'message_refs))
  (def ts-cwr/messages (session thread offset)
    (bel/cons 'array
      (map (take (drop (ts-cwr/refs session thread) offset) ${pageSize})
        (fn (r)
          (withs (m (cwr/read--resource session r)
                  source (record/get m 'reply_to_message_ref))
            (list 'array (ts-cwr/ref r) (ts-cwr/ref (record/get m 'conversation_ref))
              (symbol-to-text (record/get m 'author_ref)) (record/get m 'text)
              (if source (ts-cwr/ref source) (list 'array)) (or (record/get m 'recorded_ms) 0)))))))
  t)`;

function ref<K extends string>(raw: unknown, kind: K): Ref<K> {
  if (
    !Array.isArray(raw) || raw.length !== 3 || typeof raw[0] !== "string" ||
    raw[1] !== kind || !Number.isSafeInteger(raw[2]) || raw[2] < 1
  ) {
    throw new Error("Invalid CWR " + kind + " reference");
  }
  return Object.freeze([raw[0], kind, raw[2]] as const);
}

function messages(raw: unknown): readonly Message[] {
  if (!Array.isArray(raw)) throw new Error("Invalid CWR history");
  return raw.map((row) => {
    if (
      !Array.isArray(row) || row.length !== 6 || typeof row[2] !== "string" ||
      typeof row[3] !== "string" || !Array.isArray(row[4])
    ) {
      throw new Error("Invalid CWR message");
    }
    return Object.freeze({
      ref: ref(row[0], "message"),
      conversationRef: ref(row[1], "conversation"),
      authorRef: row[2],
      text: row[3],
      ...(row[5] ? { occurredAt: Number(row[5]) } : {}),
      replyToMessageRef: row[4].length ? ref(row[4], "message") : null,
    });
  });
}

type AdmissionRow = [
  key: string,
  metadata: string,
  conversation: number,
  message: number,
  response: number,
  state: string,
  recorded?: string,
];
export class CWR {
  #restore = new Map<number, (row: AdmissionRow) => Receipt>();
  readonly #vm: AsyncRBel;
  #namespace?: string;
  #conversations = new Map<string, Conversation>();
  #listeners = new Map<
    ReadableStreamDefaultController<Message>,
    ConversationRef
  >();
  #tail = Promise.resolve();
  #closing?: Promise<void>;

  #revision?: string;
  #paused: boolean;
  #jobs = new Map<
    string,
    {
      receipt: Receipt;
      metadata: string;
      state: string;
      recorded?: number;
      cancel: () => void;
      run: () => void;
    }
  >();
  get conversations() {
    return [...this.#conversations.values()];
  }
  get admissions() {
    return Array.from(
      this.#jobs,
      ([requestId, { receipt, metadata, state, recorded }]) => ({
        requestId,
        recorded,
        receipt,
        metadata,
        state,
      }),
    );
  }
  resume() {
    this.#paused = false;
    for (const job of this.#jobs.values()) {
      if (job.state === "pending") job.run();
    }
  }

  private constructor(vm: AsyncRBel, revision?: string, paused = false) {
    this.#paused = paused;
    this.#revision = revision;
    this.#vm = vm;
  }

  static async create(
    module: WebAssembly.Module,
    options: Options,
  ): Promise<CWR> {
    if (
      options.logRevision !== undefined &&
      (!options.logRevision || !options.capabilities?.log)
    ) {
      throw Error("A durable graph requires a revision and log capability");
    }
    return new CWR(
      await RBel.create(module, {
        sources: options.sources,
        capabilities: options.logRevision
          ? { ...options.capabilities, "cwr-now": () => String(Date.now()) }
          : options.capabilities ?? {},
      }),
      options.logRevision,
      options.paused,
    );
  }

  // A suspended evaluator accepts one call at a time. Keep each turn and
  // its subsequent history read together, including across conversations.
  #run<T>(action: () => Promise<T>): Promise<T> {
    const result = this.#tail.then(() => {
      if (this.#closing) throw new Error("CWR is closed");
      return action();
    });
    this.#tail = result.then(() => {}, () => {});
    return result;
  }

  loadPack(path: string, namespace: string): Promise<Conversation> {
    return this.#run(async () => {
      if (this.#namespace) throw new Error("Pack already loaded");
      if (
        typeof namespace !== "string" || !/^[a-z][a-z0-9-]*$/.test(namespace)
      ) {
        throw new Error("Invalid pack namespace");
      }
      await this.#vm.load(path);
      await this.#vm.eval(projection);
      this.#namespace = namespace;
      if (this.#revision) {
        for (
          const path of [
            "projects/rbel-log/log.rbel.md",
            "areas/cwr/adapters/graph-log.rbel.md",
            "areas/cwr/adapters/local-prompts.rbel.md",
          ]
        ) await this.#vm.load(path);
        const n = namespace;
        const count = await this.#vm.evalText(
          `(fn (revision)
          (do (set ${n}/graph (cwr/create--graph ${n}/pack (record/get ${n}/setup 'owner_ref) ${n}/setup ${n}/adapters))
              (let (actor old route) (cwr/get--session-binding ${n}/session)
                (set ${n}/session (cwr/open--session ${n}/graph actor route)))
              (set ts-cwr/admit (cwr/local-open ${n}/graph ${n}/session revision))
              (set ts-cwr/threads (cwr/local-threads ${n}/session))
              (unless ts-cwr/threads (set ts-cwr/threads
                (list (cwr/create--conversation ${n}/session (cwr/get--graph-resource-ref ${n}/graph 'conversations)))))
              (set ${n}/conversation (first ts-cwr/threads))
              (length ts-cwr/threads)))`,
          this.#revision,
        );
        if (typeof count !== "number" || count < 1) {
          throw Error("Missing conversations");
        }
        for (let i = 0; i < count; i++) {
          await this.#open("(pop ts-cwr/threads)");
        }
        const rows = await this.#vm.eval(
          `(cwr/local-receipts ${n}/session)`,
        ) as AdmissionRow[];
        for (const row of rows) this.#restore.get(row[2])!(row);
        if (!this.#paused) this.resume();
        return this.openConversation();
      }
      return await this.#open(namespace + "/conversation");
    });
  }

  openConversation(id?: ConversationRef): Conversation {
    if (this.#closing) throw new Error("CWR is closed");
    const conversation = id
      ? this.#conversations.get(JSON.stringify(id))
      : this.#conversations.values().next().value;
    if (!conversation) throw new Error("Conversation not open in this runtime");
    return conversation;
  }

  createConversation(): Promise<Conversation> {
    return this.#run(async () => {
      const ns = this.#namespace;
      if (!ns) throw new Error("Load a pack first");
      return await this.#open(`(cwr/create--conversation ${ns}/session
        (cwr/get--graph-resource-ref ${ns}/graph 'conversations))`);
    });
  }

  async #open(expression: string): Promise<Conversation> {
    const session = this.#namespace + "/session";
    // Keep the exact runtime reference in RBel, including for new conversations.
    const thread = `ts-cwr/thread-${this.#conversations.size}`;
    const id = ref(
      await this.#vm.eval(
        `(do (set ${thread} ${expression}) (ts-cwr/ref ${thread}))`,
      ),
      "conversation",
    );
    const read = async (offset = 0) => {
      const rows: Message[] = [];
      while (true) {
        const batch = messages(
          await this.#vm.eval(
            `(ts-cwr/messages ${session} ${thread} ${offset + rows.length})`,
          ),
        );
        rows.push(...batch);
        if (batch.length < pageSize) return rows;
      }
    };
    // CWR appends committed messages. Only project new records on each send.
    const history = await read();
    const all = this.#listeners;
    // Wasm cannot be re-entered while the provider is suspended. Keep the
    // last authorized snapshot available to subscribers during that interval.
    let snapshot: readonly Message[] | undefined;
    const publish = (message: Message) => {
      for (const [listener, target] of all) {
        if (target === id) listener.enqueue(message);
      }
    };
    const restore = (
      [key, metadata, , source, response, state, recorded]: AdmissionRow,
    ) => {
      const message = history.find((m) => m.ref[2] === source);
      if (!message) throw Error("Missing committed prompt");
      const result = Promise.withResolvers<Message>();
      result.promise.catch(() => {});
      const receipt = {
        message,
        messageRef: message.ref,
        conversationRef: id,
        completion: result.promise,
      };
      const reply = history.find((m) => m.replyToMessageRef?.[2] === source);
      if (reply) result.resolve(reply);
      else if (state !== "pending") result.reject(Error("Response failed"));
      const job = {
        receipt,
        metadata,
        state,
        recorded: recorded ? Number(recorded) : undefined,
        cancel: () => result.reject(Error("CWR is closed")),
        run: () => {
          if (job.state !== "pending") return;
          job.state = "running";
          this.#run(async () => {
            snapshot = Object.freeze(history.slice());
            try {
              job.recorded = Number(
                await this.#vm.eval(
                  `(cwr/local-run ${session} (list (first ${thread}) 'response ${response}))`,
                ),
              );
              const added = await read(history.length);
              history.push(...added);
              for (const m of added) publish(m);
              const reply = added.find((m) =>
                m.replyToMessageRef?.[2] === source
              );
              if (!reply) throw Error("Missing CWR reply");
              job.state = "completed";
              return reply;
            } finally {
              snapshot = undefined;
            }
          }).then(result.resolve, (e) => {
            job.state = "failed";
            result.reject(e);
          });
        },
      };
      this.#jobs.set(key, job);
      return receipt;
    };
    this.#restore.set(id[2], restore);
    const conversation: Conversation = {
      ref: id,
      readMessages: () =>
        snapshot && !this.#closing
          ? Promise.resolve(snapshot)
          : this.#run(read),
      events: () => {
        if (this.#closing) throw new Error("CWR is closed");
        let listener: ReadableStreamDefaultController<Message>;
        return new ReadableStream<Message>({
          start(controller) {
            listener = controller;
            all.set(listener, id);
          },
          cancel() {
            all.delete(listener);
          },
        });
      },
      sendMessage: (text, requestId, metadata = "local") => {
        if (this.#revision) {
          const key = requestId ?? crypto.randomUUID();
          const replay = () => {
            const prior = this.#jobs.get(key);
            if (!prior) return;
            if (
              prior.receipt.conversationRef !== id ||
              prior.receipt.message.text !== text || prior.metadata !== metadata
            ) {
              return Promise.reject<Receipt>(Error("Conflicting request ID"));
            }
            return Promise.resolve(prior.receipt);
          };
          // A provider may be suspended in Wasm. Known receipts need no evaluator.
          return replay() ?? this.#run(async () => {
            const existing = replay();
            if (existing) return existing;
            const refs = await this.#vm.evalText(
              `(fn (input)
            (let (tag text key metadata) (rbel/json (list 'decode input))
              (ts-cwr/admit ${thread} text key metadata)))`,
              JSON.stringify([text, key, metadata]),
            ) as [number, number, number];
            const added = await read(history.length);
            history.push(...added);
            const receipt = restore([key, metadata, ...refs, "pending"]);
            for (const m of added) publish(m);
            if (!this.#paused) this.#jobs.get(key)!.run();
            return receipt;
          });
        }

        const accepted = Promise.withResolvers<Receipt>();
        const completion: Promise<Message> = this.#run(async () => {
          // Only this queued operation can own the pending RBel continuation.
          const admitted = await this.#vm.evalText(
            `(fn (text) (do (set ts-cwr/pending (cwr/admit--prompt ${session} ${thread} text))
              (ts-cwr/ref (record/get (first ts-cwr/pending) 'message_ref))))`,
            text,
          );
          const added = await read(history.length);
          history.push(...added);
          const message = added.at(-1);
          if (
            !message || JSON.stringify(message.ref) !== JSON.stringify(admitted)
          ) {
            throw new Error("Missing admitted CWR message");
          }
          snapshot = Object.freeze(history.slice());
          try {
            accepted.resolve({
              conversationRef: id,
              messageRef: message.ref,
              message,
              completion,
            });
            publish(message);
            await this.#vm.eval(
              "(let respond (second ts-cwr/pending) (set ts-cwr/pending nil) (respond) t)",
            );
            const [reply] = await read(history.length);
            if (
              !reply ||
              JSON.stringify(reply.replyToMessageRef) !==
                JSON.stringify(message.ref)
            ) {
              throw new Error("Missing CWR reply");
            }
            history.push(reply);
            snapshot = undefined;
            publish(reply);
            return reply;
          } finally {
            snapshot = undefined;
          }
        });
        // Before admission, reject sendMessage. Afterwards the caller owns
        // the completion promise, even if it only consumes the message stream.
        completion.catch(accepted.reject);
        return accepted.promise;
      },
    };
    this.#conversations.set(JSON.stringify(id), conversation);
    return conversation;
  }

  close(): Promise<void> {
    if (!this.#closing) {
      for (const listener of this.#listeners.keys()) listener.close();
      this.#listeners.clear();
      this.#conversations.clear();
      this.#restore.clear();
      for (const job of this.#jobs.values()) job.cancel();
      this.#jobs.clear();
      this.#closing = this.#vm.close();
    }
    return this.#closing;
  }
}
