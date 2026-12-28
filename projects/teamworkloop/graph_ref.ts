// Parse protocol roots before URL tooling can reinterpret @ as userinfo.
// The caller owns the current graph binding and the optional local name.
const id =
  "[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}";
const absolute = new RegExp(
  "^cwp://(" + id + ")(?:@([a-zA-Z0-9._:-]+))?/([a-z][a-z0-9_]*)/(" + id + ")$",
);
const local = new RegExp(
  "^~(@|[a-z][a-z0-9_-]*)/([a-z][a-z0-9_]*)/(" + id + ")$",
);

export function parseGraphRef(text: string, current: string, alias?: string) {
  const named = local.exec(text);
  if (named && named[1] !== "@" && named[1] !== alias) return;
  const match = absolute.exec(
    named ? current + "/" + named[2] + "/" + named[3] : text,
  );
  if (!match) return;
  const [, graph, checkpoint, collection, key] = match;
  const root = "cwp://" + graph;
  if (root !== current) return;
  return { graph: root, checkpoint, collection, key };
}
