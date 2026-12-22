// Loopback rehearsal only. Serve the four disposable files used by the test.
export function viewer(root: string) {
  return async (request: Request) => {
    const path = new URL(request.url).pathname;
    if (path === "/") {
      return new Response(
        Array.from(Deno.readDirSync(root), (entry) => entry.name).join("\n"),
      );
    }
    if (["/INTENT.md", "/note.md", "/brief.md", "/draft.md"].includes(path)) {
      return new Response(await Deno.readTextFile(root + path));
    }
    return new Response(null, { status: 404 });
  };
}
