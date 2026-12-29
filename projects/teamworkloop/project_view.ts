import { parseGraphRef } from "./graph_ref.ts";
import { isUuidRef, type UuidRefs } from "./uuid_refs.ts";

// Host-owned state. The client supplies only a bookmark and optional post.
// The project graph contains references to conversations in the source store.
export type Project = {
  graphRef: string;
  conversations: ReadonlySet<string>;
  members: ReadonlyMap<string, "read" | "participate">;
};

type Post = { id: number; author: string; text: string };
type Store = {
  history(member: string, conversation: number): Promise<Post[]>;
  send(member: string, conversation: number, text: string): Promise<Post>;
};

export function projectView(
  refs: UuidRefs,
  current: () => Project,
  member: string,
  store: Store,
) {
  const graphRef = current().graphRef;
  function allowed(bookmark: string, write = false) {
    const project = current();
    const role = project.members.get(member);
    return project.graphRef === graphRef &&
      (role === "participate" || (!write && role === "read")) &&
      project.conversations.has(bookmark);
  }

  // Accept qualified aliases only in the selected graph. Never return the
  // backing graph, its directory, parent links, receipts or local keys.
  function canonical(kind: "messages" | "conversations", ref: string) {
    if (isUuidRef(ref)) return ref;
    const parsed = parseGraphRef(ref, graphRef);
    if (
      parsed && !parsed.checkpoint && parsed.collection === kind &&
      ref.startsWith("cwp://")
    ) return "cwp://" + parsed.key;
  }
  function roomId(ref: string, write = false) {
    if (!isUuidRef(ref) || !allowed(ref, write)) return;
    const id = refs.lookup("conversations", ref);
    if (typeof id === "number") return id;
  }
  function message(conversationRef: string, post: Post) {
    return {
      conversationRef,
      messageRef: refs.ref("messages", post.id),
      author: post.author,
      text: post.text,
    };
  }
  return {
    list() {
      return [...current().conversations].filter((ref) =>
        roomId(ref) !== undefined
      );
    },
    async resolve(ref: string) {
      const room = canonical("conversations", ref);
      const post = canonical("messages", ref);
      if (room === undefined && post === undefined) return;
      for (const conversationRef of current().conversations) {
        if (room !== conversationRef && !post) continue;
        const id = roomId(conversationRef);
        if (id === undefined) continue;
        const rows = await store.history(member, id);
        if (!allowed(conversationRef)) return;
        if (room === conversationRef) {
          return {
            conversationRef,
            messages: rows.map((row) => message(conversationRef, row)),
          };
        }
        const row = rows.find((row) => refs.ref("messages", row.id) === post);
        if (row) return message(conversationRef, row);
      }
    },
    async send(ref: string, text: string) {
      const conversationRef = canonical("conversations", ref);
      if (!conversationRef) return;
      const id = roomId(conversationRef, true);
      if (id === undefined) return;
      const row = await store.send(member, id, text);
      if (allowed(conversationRef)) return message(conversationRef, row);
    },
  };
}
