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
  sendMessage(text: string): Promise<Receipt>;
  events(): ReadableStream<Message>;
}
export interface Options {
  sources: ReadonlyMap<string, string>;
  capabilities?: Readonly<Record<string, Capability>>;
}

// Project only resources the pack's session can read. Symbols cross as names.
// RBel nil and the empty string share a representation, so absent links use [].
const pageSize = 32;
const projection = `(do
  (def ts-cwr/ref (r) (list 'array (nom (first r)) (nom (second r)) (third r)))
  (def ts-cwr/refs (session thread)
    (record/get (cwr/read--resource session thread) 'message_refs))
  (def ts-cwr/messages (session thread offset)
    (bel/cons 'array
      (map (take (drop offset (ts-cwr/refs session thread)) ${pageSize})
        (fn (r)
          (withs (m (cwr/read--resource session r)
                  source (record/get m 'reply_to_message_ref))
            (list 'array (ts-cwr/ref r) (ts-cwr/ref (record/get m 'conversation_ref))
              (nom (record/get m 'author_ref)) (record/get m 'text)
              (if source (ts-cwr/ref source) (list 'array))))))))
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
      !Array.isArray(row) || row.length !== 5 || typeof row[2] !== "string" ||
      typeof row[3] !== "string" || !Array.isArray(row[4])
    ) {
      throw new Error("Invalid CWR message");
    }
    return Object.freeze({
      ref: ref(row[0], "message"),
      conversationRef: ref(row[1], "conversation"),
      authorRef: row[2],
      text: row[3],
      replyToMessageRef: row[4].length ? ref(row[4], "message") : null,
    });
  });
}

export class CWR {
  readonly #vm: AsyncRBel;
  #namespace?: string;
  #conversations = new Map<string, Conversation>();
  #listeners = new Map<
    ReadableStreamDefaultController<Message>,
    ConversationRef
  >();
  #tail = Promise.resolve();
  #closing?: Promise<void>;

  private constructor(vm: AsyncRBel) {
    this.#vm = vm;
  }

  static async create(
    module: WebAssembly.Module,
    options: Options,
  ): Promise<CWR> {
    return new CWR(
      await RBel.create(module, {
        sources: options.sources,
        capabilities: options.capabilities ?? {},
      }),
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
      sendMessage: (text) => {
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
      this.#closing = this.#vm.close();
    }
    return this.#closing;
  }
}
