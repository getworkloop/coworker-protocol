// One authenticated subscription to a durable CWR conversation.
import { TextLineStream } from "jsr:@std/streams@1/text-line-stream";

type Ref<K extends string> = readonly [string, K, number];
type Message = {
  ref: Ref<"message">;
  conversationRef: Ref<"conversation">;
  text: string;
  authorRef: string;
  replyToMessageRef: Ref<"message"> | null;
};

export async function connectRoom(
  invitePath: string,
  hostname: string,
  port: number,
) {
  const { token, cert } = JSON.parse(await Deno.readTextFile(invitePath));
  const tcp = await Deno.connect({ hostname, port });
  const tls = await Deno.startTls(tcp, {
    hostname: "launch.local",
    caCerts: [cert],
  });
  const lines = tls.readable.pipeThrough(new TextDecoderStream())
    .pipeThrough(new TextLineStream()).getReader();
  const writer = tls.writable.getWriter();
  const write = (s: string) => writer.write(new TextEncoder().encode(s + "\n"));
  const disconnected = Error(
    "TeamWorkloop disconnected. Reopen the workspace to catch up.",
  );
  const receive = async () => {
    const { done, value } = await lines.read();
    if (done) throw disconnected;
    return JSON.parse(value);
  };
  const history: Message[] = [];
  const listeners = new Set<ReadableStreamDefaultController<Message>>();
  const waiting = new Map<
    string,
    ReturnType<typeof Promise.withResolvers<Message>>
  >();
  const replies = new Map<
    number,
    ReturnType<typeof Promise.withResolvers<Message>>
  >();
  const ref = ["launch", "conversation", 1] as const;
  let closed = false;
  function close(error?: Error) {
    if (closed) return;
    closed = true;
    for (const c of listeners) error ? c.error(error) : c.close();
    for (const p of [...waiting.values(), ...replies.values()]) {
      p.reject(error ?? disconnected);
    }
    listeners.clear();
    waiting.clear();
    replies.clear();
    try {
      tls.close();
    } catch { /* already disconnected */ }
  }
  function messageRef(value: unknown): Ref<"message"> {
    if (
      !Array.isArray(value) || value.length !== 3 || value[0] !== ref[0] ||
      value[1] !== "message" || !Number.isSafeInteger(value[2]) || value[2] < 1
    ) throw disconnected;
    return [value[0], value[1], value[2]];
  }
  function append(frame: unknown[]) {
    const [kind, id, author, text, source, request] = frame;
    // History and live events precede any receipt for a repeated send.
    if ((kind === "replay" || kind === "conflict") && typeof id === "string") {
      const pending = waiting.get(id);
      if (!pending) throw disconnected;
      if (kind === "conflict") {
        pending.reject(Error("Conflicting request ID"));
      } else {
        const key = messageRef(frame[2])[2];
        const original = history.find((m) => m.ref[2] === key);
        if (!original) throw disconnected;
        pending.resolve(original);
      }
      waiting.delete(id);
      return;
    }
    if (
      kind !== "message" ||
      typeof author !== "string" || typeof text !== "string"
    ) throw disconnected;
    const message: Message = {
      ref: messageRef(id),
      conversationRef: ref,
      authorRef: author,
      text,
      replyToMessageRef: source === null ? null : messageRef(source),
    };
    history.push(message);
    for (const c of listeners) c.enqueue(message);
    if (typeof request === "string") {
      waiting.get(request)?.resolve(message);
      waiting.delete(request);
    }
    if (message.replyToMessageRef) {
      const key = message.replyToMessageRef[2];
      replies.get(key)?.resolve(message);
      replies.delete(key);
    }
  }
  const timeout = setTimeout(() => close(disconnected), 30000);
  try {
    await write("desktop-v1 " + token);
    const [version, self, people, enabled, count] = await receive();
    if (version !== "desktop-v1" || !enabled || !people.includes(self)) {
      throw disconnected;
    }
    for (let i = 0; i < count; i++) append(await receive());
    const watch = async () => {
      while (!closed) append(await receive());
    };
    void watch().catch(() => close(disconnected));
    const chat = {
      ref,
      readMessages() {
        if (closed) return Promise.reject(disconnected);
        return Promise.resolve(history.slice());
      },
      events() {
        let listener: ReadableStreamDefaultController<Message>;
        return new ReadableStream<Message>({
          start(c) {
            listener = c;
            if (closed) c.error(disconnected);
            else listeners.add(c);
          },
          cancel() {
            listeners.delete(listener);
          },
        });
      },
      async sendMessage(text: string, request: string = crypto.randomUUID()) {
        if (closed) throw disconnected;
        if (
          !text.trim() || [...text].length > 1000 ||
          /[\p{C}\p{Zl}\p{Zp}\p{Zs}]/u.test(text.replaceAll(" ", ""))
        ) {
          throw Error("Send one printable line of up to 1000 characters.");
        }
        if (!/^[ -~]{1,64}$/.test(request) || waiting.has(request)) {
          throw Error("Invalid or pending request ID");
        }
        const pending = Promise.withResolvers<Message>();
        waiting.set(request, pending);
        void write(JSON.stringify([request, text])).catch(() =>
          close(disconnected)
        );
        const message = await pending.promise;
        let completion = Promise.resolve(message);
        if (/^\s*@assistant(?:\s|$)/u.test(text)) {
          if (closed) throw disconnected;
          const key = message.ref[2];
          const answered = history.find((m) =>
            m.replyToMessageRef?.[2] === key
          );
          if (answered) {
            completion = Promise.resolve(answered);
          } else {
            const reply = replies.get(key) ?? Promise.withResolvers<Message>();
            replies.set(key, reply);
            completion = reply.promise;
          }
        }
        return {
          conversationRef: ref,
          messageRef: message.ref,
          message,
          completion,
        };
      },
    };
    return {
      room: { self: String(self), people: people as string[] },
      loadPack() {
        return Promise.resolve(chat);
      },
      createConversation(): Promise<never> {
        return Promise.reject(
          Error("Open the existing TeamWorkloop conversation."),
        );
      },
      close() {
        close();
        return Promise.resolve();
      },
    };
  } catch (error) {
    close();
    throw error;
  } finally {
    clearTimeout(timeout);
  }
}
