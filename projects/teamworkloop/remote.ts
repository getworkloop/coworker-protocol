import {
  type Bullet,
  type Citation,
  type Intent,
  validBullets,
} from "./intent.ts";
import { dialRoom } from "./room_host.ts";
import { readEvent, request as graphRequest } from "./graph_protocol.ts";
// One authenticated stream for the shared channels and their threads.
import { TextLineStream } from "jsr:@std/streams@1/text-line-stream";

type Ref<K extends string> = readonly [string, K, number];
type Manifest = [string, string, string, string][];
type Message = {
  work?: unknown;
  files?: Manifest;
  ref: Ref<"message">;
  conversationRef: Ref<"conversation">;
  text: string;
  occurredAt?: number;
  authorRef: string;
  replyToMessageRef: Ref<"message"> | null;
};

type Level = [number, string, number, [number, string, string][]];
type Plan = [
  number,
  Level[],
  Level[],
  [number, string[], string[]][],
  [number, number, number, number, string, string, string][],
];
function describePlan([checkpoint, before, after, changes, history]: Plan) {
  const levels = (rows: Level[]) =>
    rows.map(([conversation, title, revision, bullets]) => ({
      conversation,
      title,
      revision,
      bullets: bullets.map(([id, section, text]) => ({ id, section, text })),
    }));
  return {
    checkpoint,
    before: levels(before),
    after: levels(after),
    changes: changes.map(([conversation, old, next]) => ({
      conversation,
      gained: next.filter((x) => !old.includes(x)),
      lost: old.filter((x) => !next.includes(x)),
    })),
    history: history.map((
      [conversation, from, to, source, actor, time, reason],
    ) => ({ conversation, from, to, source, actor, time, reason })),
  };
}
export type ConversationMetadata = {
  conversation: number;
  title: string;
  parent: number;
  source: number;
  summary: string;
  revision: number;
  editor: string;
  canEdit: boolean;
};

export async function connectRoom(
  invitePath: string,
  hostname: string,
  port: number,
) {
  const { token, cert } = JSON.parse(await Deno.readTextFile(invitePath));
  const tcp = await dialRoom(
    hostname,
    (host) => Deno.connect({ hostname: host, port }),
  );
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
    return readEvent(value);
  };
  const history: Message[] = [];
  const listeners = new Set<ReadableStreamDefaultController<Message>>();
  const waiting = new Map<
    string,
    ReturnType<typeof Promise.withResolvers<Message>>
  >();
  const pendingSources = new Map<number, number>();
  const stopped = new Map<number, number>();
  const stopListeners = new Map<number, (source: number) => void>();
  const stops = new Map<
    string,
    ReturnType<typeof Promise.withResolvers<boolean>>
  >();
  const reads = new Map<
    string,
    ReturnType<typeof Promise.withResolvers<void>>
  >();
  const positions = new Map<number, number>();
  const positionListeners = new Map<number, () => void>();
  let supportsFiles = false;
  const downloads = new Map<
    string,
    ReturnType<typeof Promise.withResolvers<string>>
  >();
  let supportsReads = false;
  let supportsStop = false;
  const replies = new Map<
    number,
    ReturnType<typeof Promise.withResolvers<Message>>
  >();
  const ref = ["launch", "conversation", 1] as const;
  type Chat = ReturnType<typeof makeChat>;
  const chats = new Map<number, Chat>();
  const edits = new Map<
    string,
    ReturnType<typeof Promise.withResolvers<Chat>>
  >();
  let changed: ((chat: Chat) => void) | undefined;
  function edit(
    request: string,
    title: string,
    target: number,
    op: string,
    source = 0,
  ): Promise<Chat> {
    if (
      closed || edits.has(request) || waiting.has(request) ||
      !/^[ -~]{1,64}$/.test(request) ||
      !title.trim() || title.length > 100 ||
      /[\p{C}\p{Zl}\p{Zp}]/u.test(title) ||
      !Number.isSafeInteger(source) || source < -1 || !chats.has(target)
    ) return Promise.reject(Error("Invalid conversation request"));
    const pending = Promise.withResolvers<Chat>();
    edits.set(request, pending);
    const fields = op === "create-channel"
      ? { name: title }
      : op === "create"
      ? { title, parent: target, source }
      : op === "rename"
      ? { conversation: target, title }
      : { conversation: target };
    void write(
      graphRequest(request, op === "create" ? "create-branch" : op, fields),
    ).catch(() => close(disconnected));
    return pending.promise;
  }
  let supportsChain = false;
  const plans = new Map<
    string,
    ReturnType<typeof Promise.withResolvers<Plan>>
  >();
  async function inspect(conversation: number, to?: number) {
    if (closed || !supportsChain) throw Error("Intent chain unavailable");
    const id = crypto.randomUUID();
    const pending = Promise.withResolvers<Plan>();
    const from = chats.get(conversation)?.parent;
    if (to !== undefined && (!from || !chats.has(to))) {
      throw Error("Invalid move");
    }
    plans.set(id, pending);
    void write(
      graphRequest(
        id,
        to === undefined ? "read-intent-chain" : "preview-move",
        to === undefined ? { conversation } : { conversation, from, to },
      ),
    ).catch(() => close(disconnected));
    return describePlan(await pending.promise);
  }
  let supportsIntent = false;
  const intents = new Map<
    string,
    ReturnType<typeof Promise.withResolvers<Intent>>
  >();
  function fetchIntent(
    conversation: number,
    revision: number,
    edits?: (Omit<Bullet, "id"> & { id?: number })[],
  ) {
    if (closed || !supportsIntent) {
      return Promise.reject(Error("Conversation intent unavailable"));
    }
    const bullets = edits?.map((b) => [b.id ?? 0, b.section, b.text]);
    if (
      !Number.isSafeInteger(revision) || revision < 0 ||
      (bullets && !validBullets(bullets))
    ) return Promise.reject(Error("Invalid intent"));
    const id = crypto.randomUUID();
    const pending = Promise.withResolvers<Intent>();
    intents.set(id, pending);
    void write(
      graphRequest(
        id,
        bullets ? "set-conversation-intent" : "read-conversation-intent",
        { conversation, revision, bullets },
      ),
    ).catch(() => close(disconnected));
    return pending.promise;
  }
  let supportsMetadata = false;
  const metadata = new Map<
    string,
    ReturnType<typeof Promise.withResolvers<ConversationMetadata>>
  >();
  function fetchMetadata(
    conversation: number,
    change?: { summary: string; revision: number },
  ) {
    if (closed || !supportsMetadata) {
      return Promise.reject(Error("Conversation metadata unavailable"));
    }
    if (
      change &&
      (Array.from(change.summary).length > 4096 ||
        !Number.isSafeInteger(change.revision) || change.revision < 0)
    ) {
      return Promise.reject(Error("Invalid Summary edit"));
    }
    const id = crypto.randomUUID();
    const pending = Promise.withResolvers<ConversationMetadata>();
    metadata.set(id, pending);
    void write(
      graphRequest(
        id,
        change ? "set-conversation-summary" : "read-conversation-metadata",
        { conversation, ...change },
      ),
    )
      .catch(() => close(disconnected));
    return pending.promise;
  }
  let closed = false;
  function close(error?: Error) {
    if (closed) return;
    closed = true;
    for (const pending of downloads.values()) pending.reject(disconnected);
    downloads.clear();
    for (const pending of metadata.values()) {
      pending.reject(error ?? disconnected);
    }
    for (const pending of intents.values()) {
      pending.reject(error ?? disconnected);
    }
    for (const p of plans.values()) p.reject(disconnected);
    plans.clear();
    intents.clear();
    metadata.clear();
    for (const read of reads.values()) read.reject(error ?? disconnected);
    reads.clear();
    for (const c of listeners) error ? c.error(error) : c.close();
    for (
      const p of [...edits.values(), ...waiting.values(), ...replies.values()]
    ) {
      p.reject(error ?? disconnected);
    }
    for (const p of stops.values()) p.reject(error ?? disconnected);
    stops.clear();
    listeners.clear();
    waiting.clear();
    edits.clear();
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
  const updates = new Map<
    number,
    (source: number, text: string, activity?: unknown) => void
  >();
  function append(frame: unknown[]) {
    if (frame[0] === "govern" || frame[0] === "govern-error") {
      const id = String(frame[1]);
      const p = plans.get(id);
      plans.delete(id);
      if (frame[0] === "govern-error") {
        (p ?? edits.get(id))?.reject(Error(String(frame[2])));
        edits.delete(id);
      } else if (p && Array.isArray(frame[2])) p.resolve(frame[2] as Plan);
      else throw disconnected;
      return;
    }
    if (
      frame[0] === "conversation-intent" ||
      frame[0] === "conversation-intent-error"
    ) {
      const [, id, conversation, revision, editor, rows] = frame;
      const pending = typeof id === "string" && intents.get(id);
      if (!pending) throw disconnected;
      if (frame[0] === "conversation-intent-error") {
        pending.reject(Error(String(conversation)));
      } else {
        if (
          typeof conversation !== "number" || typeof revision !== "number" ||
          typeof editor !== "string" || !validBullets(rows, true)
        ) throw disconnected;
        pending.resolve({
          conversation,
          revision,
          editor,
          bullets: rows.map(([id, section, text]) => ({ id, section, text })),
        });
      }
      intents.delete(id);
      return;
    }
    if (
      frame[0] === "conversation-metadata" ||
      frame[0] === "conversation-metadata-error"
    ) {
      const [
        ,
        id,
        conversation,
        title,
        parent,
        source,
        summary,
        revision,
        editor,
        canEdit,
      ] = frame;
      if (typeof id !== "string") throw disconnected;
      const pending = metadata.get(id);
      if (!pending) throw disconnected;
      if (frame[0] === "conversation-metadata-error") {
        pending.reject(Error(String(conversation)));
      } else {
        if (
          typeof conversation !== "number" || typeof title !== "string" ||
          typeof parent !== "number" || typeof source !== "number" ||
          typeof summary !== "string" || typeof revision !== "number" ||
          typeof editor !== "string" || typeof canEdit !== "boolean"
        ) throw disconnected;
        pending.resolve({
          conversation,
          title,
          parent,
          source,
          summary,
          revision,
          editor,
          canEdit,
        });
      }
      metadata.delete(id);
      return;
    }
    if (supportsReads && frame[0] === "read-position") {
      const [, room, id, receipt] = frame;
      if (
        typeof room !== "number" || typeof id !== "number" ||
        !Number.isSafeInteger(id) || id < 0
      ) throw disconnected;
      if (id > (positions.get(room) ?? 0)) {
        positions.set(room, id);
        positionListeners.get(room)?.();
      }
      if (typeof receipt === "string") {
        if (frame[4] === "maintenance") {
          reads.get(receipt)?.reject(
            Error("Graph maintenance. Read position unchanged."),
          );
        } else reads.get(receipt)?.resolve();
        reads.delete(receipt);
      }
      return;
    }
    if (supportsStop && frame[0] === "pending") {
      const [, room, source] = frame;
      if (typeof room !== "number" || typeof source !== "number") {
        throw disconnected;
      }
      pendingSources.set(source, room);
      return;
    }
    if (supportsStop && frame[0] === "stopped") {
      const [, room, source] = frame;
      if (typeof room !== "number" || typeof source !== "number") {
        throw disconnected;
      }
      pendingSources.delete(source);
      stopped.set(source, room);
      stopListeners.get(room)?.(source);
      replies.get(source)?.reject(Error("Response stopped"));
      replies.delete(source);
      return;
    }
    if (supportsStop && frame[0] === "stop-result") {
      const [, key, result] = frame;
      if (typeof key !== "string" || !stops.has(key)) throw disconnected;
      stops.get(key)!.resolve(result === "stopped");
      stops.delete(key);
      return;
    }
    if (frame[0] === "progress") {
      const [, room, source, text] = frame;
      if (
        typeof room === "number" && typeof source === "number" &&
        typeof text === "string"
      ) updates.get(room)?.(source, text, frame[4]);
      return;
    }
    const [kind, id, author, text, source, request] = frame;
    if (
      kind === "conflict" && typeof id === "string" && author === "maintenance"
    ) {
      const pending = edits.get(id) ?? waiting.get(id);
      if (!pending) throw disconnected;
      pending.reject(
        Error(
          "Graph maintenance. Retry with the same request ID after it reopens.",
        ),
      );
      edits.delete(id);
      waiting.delete(id);
      return;
    }
    if (kind === "file" && typeof id === "string") {
      const pending = downloads.get(id);
      downloads.delete(id);
      if (typeof author === "string") pending?.resolve(author);
      else pending?.reject(Error("Attachment unavailable"));
      return;
    }
    if (kind === "conversation" && Array.isArray(id)) {
      const [n, title, parent, sourceId, status, announcementId, capabilities] =
        id;
      const chat = chats.get(n) ?? makeChat(n);
      Object.assign(chat, {
        title,
        parent,
        sourceId,
        announcementId,
        capabilities,
        archived: status === "archived",
      });
      chats.set(n, chat);
      changed?.(chat);
      if (typeof author === "string") {
        edits.get(author)?.resolve(chat);
        edits.delete(author);
      }
      return;
    }
    if (kind === "conflict" && typeof id === "string" && edits.has(id)) {
      edits.get(id)!.reject(Error("Invalid thread or conflicting request ID"));
      edits.delete(id);
      return;
    }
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
    const room = chats.get(Number(frame[6]));
    if (!room) throw disconnected;
    const message: Message = {
      ref: messageRef(id),
      ...(frame[9] ? { work: frame[9] } : {}),
      files: supportsFiles ? frame[8] as Manifest : undefined,
      conversationRef: room.ref,
      authorRef: author,
      occurredAt: typeof frame[7] === "number" && frame[7] > 0 &&
          frame[7] <= 8640000000000000
        ? frame[7]
        : undefined,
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
      pendingSources.delete(key);
      replies.get(key)?.resolve(message);
      replies.delete(key);
    }
  }
  function makeChat(n: number) {
    const ref = ["launch", "conversation", n] as const;
    return {
      ref,
      title: "",
      parent: 0,
      sourceId: 0,
      announcementId: undefined as number | undefined,
      archived: false,
      capabilities: undefined as string[] | undefined,
      readMetadata: () => fetchMetadata(n),
      readIntentChain: () => inspect(n),
      async previewMove(to: number) {
        const from = chats.get(n)?.parent;
        const plan = await inspect(n, to);
        const checkpoint = plan.checkpoint;
        return {
          ...plan,
          confirm(reason: string): Promise<Chat> {
            if (closed || !reason.trim() || reason.length > 500) {
              return Promise.reject(
                Error("Provide a move reason (1–500 characters)"),
              );
            }
            const id = crypto.randomUUID();
            const pending = Promise.withResolvers<Chat>();
            edits.set(id, pending);
            void write(
              graphRequest(id, "move-conversation", {
                conversation: n,
                from,
                to,
                checkpoint,
                reason,
              }),
            ).catch(() => close(disconnected));
            return pending.promise;
          },
        };
      },
      readIntent: (revision = 0) => fetchIntent(n, revision),
      setIntent: (
        bullets: (Omit<Bullet, "id"> & { id?: number })[],
        revision: number,
      ) => fetchIntent(n, revision, bullets),
      async resolveIntent(citation: Citation) {
        const { conversation, revision, bullet } = citation;
        if (
          ![conversation, revision, bullet].every((id) =>
            Number.isSafeInteger(id) && id > 0
          )
        ) {
          throw Error("Invalid intent citation");
        }
        const saved = await fetchIntent(conversation, revision);
        const match = saved.bullets.find((b) => b.id === bullet);
        if (
          !match || saved.conversation !== conversation ||
          saved.revision !== revision
        ) throw Error("Unavailable intent citation");
        return match;
      },
      setSummary: (summary: string, revision: number) =>
        fetchMetadata(n, { summary, revision }),
      rename(title: string, request: string = crypto.randomUUID()) {
        return edit(request, title, n, "rename");
      },
      restore(request: string = crypto.randomUUID()) {
        return edit(request, "restore", n, "restore");
      },
      archive(request: string = crypto.randomUUID()) {
        return edit(request, "archive", n, "archive");
      },
      stopResponse: supportsStop
        ? (source: number, request: string) => {
          if (
            closed || stops.has(request) || !/^[ -~]{1,64}$/.test(request)
          ) throw Error("Invalid stop request");
          const result = Promise.withResolvers<boolean>();
          stops.set(request, result);
          void write(
            graphRequest(request, "stop", { conversation: n, message: source }),
          )
            .catch(() => close(disconnected));
          return result.promise;
        }
        : undefined,
      readPosition: supportsReads ? () => positions.get(n) ?? 0 : undefined,
      onReadPosition(fn: () => void) {
        positionListeners.set(n, fn);
      },
      readThrough: supportsReads
        ? async (id: number) => {
          if (closed) throw disconnected;
          const receipt = crypto.randomUUID();
          const result = Promise.withResolvers<void>();
          reads.set(receipt, result);
          void write(
            graphRequest(receipt, "read-through", {
              conversation: n,
              message: id,
            }),
          )
            .catch(() => close(disconnected));
          await result.promise;
          if ((positions.get(n) ?? 0) < id) throw Error("Message unavailable");
        }
        : undefined,
      pendingSources() {
        return [...pendingSources].filter(([, room]) => room === n).map((
          [source],
        ) => source);
      },
      onStopped(fn: (source: number) => void) {
        stopListeners.set(n, fn);
        for (const [source, room] of stopped) if (room === n) fn(source);
      },
      onProgress(
        fn: (source: number, text: string, activity?: unknown) => void,
      ) {
        updates.set(n, fn);
      },
      readMessages() {
        if (closed) return Promise.reject(disconnected);
        return Promise.resolve(
          history.filter((m) => m.conversationRef[2] === n),
        );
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
        }).pipeThrough(
          new TransformStream<Message, Message>({
            transform(m, c) {
              if (m.conversationRef[2] === n) c.enqueue(m);
            },
          }),
        );
      },
      async sendMessage(
        text: string,
        request: string = crypto.randomUUID(),
        _metadata?: string,
        files?: [string, string, string][],
      ) {
        if (closed) throw disconnected;
        if (
          !text.trim() || /[\p{Cc}\p{Cs}]/u.test(text.replace(/[\t\n\r]/g, ""))
        ) throw Error("Enter text without control characters.");
        if (
          !/^[ -~]{1,64}$/.test(request) || edits.has(request) ||
          waiting.has(request)
        ) {
          throw Error("Invalid or pending request ID");
        }
        if (files?.length && !supportsFiles) {
          throw Error("Attachments unavailable");
        }
        const frame = graphRequest(request, "send-message", {
          conversation: n,
          text,
          files: files?.length ? files : undefined,
        });
        if (frame.length > 16 * 1024 * 1024) {
          throw Error("Message exceeds the room frame size.");
        }
        const pending = Promise.withResolvers<Message>();
        waiting.set(request, pending);
        void write(frame).catch(() => close(disconnected));
        const message = await pending.promise;
        let completion = Promise.resolve(message);
        if (/^\s*@assistant(?:\s|$)/u.test(text)) {
          if (closed) throw disconnected;
          const key = message.ref[2];
          const answered = history.find((m) =>
            m.replyToMessageRef?.[2] === key
          );
          if (stopped.has(key)) {
            completion = Promise.reject(Error("Response stopped"));
          } else if (answered) {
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
  }
  const timeout = setTimeout(() => close(disconnected), 30000);
  try {
    await write("cwr-rbel-v1 " + token);
    const [
      version,
      self,
      people,
      enabled,
      capability,
      stop,
      channels,
      reads,
      files,
      capabilities,
    ] = await receive();
    if (
      version !== "desktop-v2" || !enabled || !Array.isArray(people) ||
      !people.includes(self) ||
      (capabilities !== undefined && !Array.isArray(capabilities))
    ) {
      throw disconnected;
    }
    supportsChain = capabilities?.includes("intent-chain-v1") ?? false;
    supportsIntent = capabilities?.includes("conversation-intent-v1") ?? false;
    supportsMetadata = capabilities?.includes("conversation-metadata-v1") ??
      false;
    supportsFiles = files === "attachments-v1";
    supportsReads = reads === "read-positions";
    if (supportsReads) await write("(subscribe-reads)");
    supportsStop = stop === "stop";
    if (supportsStop) await write("(subscribe-stop)");
    if (capability === "progress") await write("(subscribe-progress)");
    while (true) {
      const frame = await receive();
      if (frame[0] === "ready") {
        if (!supportsStop) break;
        continue;
      }
      if (supportsStop && frame[0] === "stops-ready") break;
      append(frame);
    }
    const watch = async () => {
      while (!closed) append(await receive());
    };
    void watch().catch(() => close(disconnected));
    return {
      capabilities,
      graphId: new Uint8Array(
        await crypto.subtle.digest("SHA-256", new TextEncoder().encode(cert)),
      ).toHex(),
      room: { self: String(self), people: people as string[] },
      readFile: supportsFiles
        ? (n: number, message: number, index: number) => {
          if (closed) return Promise.reject(disconnected);
          const id = crypto.randomUUID();
          const pending = Promise.withResolvers<string>();
          downloads.set(id, pending);
          void write(
            graphRequest(id, "read-file", { conversation: n, message, index }),
          )
            .catch(() => close(disconnected));
          return pending.promise;
        }
        : undefined,
      get conversations() {
        return [...chats.values()];
      },
      onConversation(fn: (chat: Chat) => void) {
        changed = fn;
        for (const chat of chats.values()) fn(chat);
      },
      loadPack() {
        return Promise.resolve(chats.get(1)!);
      },
      createChannel: channels === "create-channel"
        ? (title: string, request: string) =>
          /^#[a-z0-9]+(?:-[a-z0-9]+)*$/.test(title)
            ? edit(request, title, 1, "create-channel")
            : Promise.reject(Error("Invalid channel name"))
        : undefined,
      createConversation(
        title = "New thread",
        parent = 1,
        source = 0,
        request: string = crypto.randomUUID(),
      ) {
        return edit(request, title, parent, "create", source);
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
