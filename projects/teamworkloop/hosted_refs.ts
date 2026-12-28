import type { DiscoveryPage } from "./worker_transport.ts";

// Only the room's validated publicBase can supply this binding. The fallback
// invocation ID (certificate digest) is never a shareable name.
export function resolveFields(
  base: string | undefined,
  args: Record<string, unknown>,
) {
  const ref = args.ref;
  if (
    !base || Object.keys(args).length !== 1 || typeof ref !== "string" ||
    !ref.startsWith(base + "/")
  ) return;
  const match = /^(messages|conversations)\/([1-9][0-9]*)$/.exec(
    ref.slice(base.length + 1),
  );
  if (!match || !Number.isSafeInteger(Number(match[2]))) return;
  return {
    [match[1] === "messages" ? "message_id" : "conversation_id"]: Number(
      match[2],
    ),
  };
}

const paths = new Map([
  ["message_id", "messages"],
  ["conversation_id", "conversations"],
  ["source_message_id", "messages"],
  ["parent_conversation_id", "conversations"],
]);

// Decorate only authorized rows, never continuation positions.
export function bindPage(base: string | undefined, page: DiscoveryPage | null) {
  if (!base || !page) return page;
  for (const [kind, value] of page) {
    if (kind === "next") continue;
    for (const row of kind === "results" ? value : [value]) {
      for (const [key, id] of row) {
        const path = paths.get(key);
        if (
          path && typeof id === "number" && Number.isSafeInteger(id) && id > 0
        ) {
          row.push([key.slice(0, -3) + "_ref", base + "/" + path + "/" + id]);
        }
      }
    }
  }
  return page;
}
