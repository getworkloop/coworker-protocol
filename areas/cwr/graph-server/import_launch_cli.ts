import { GraphServer } from "./server.ts";
if (import.meta.main) {
  Deno.umask(0o077);
  const [root, port, source, id, owner, position, sha256] = Deno.args;
  if (Deno.args.length !== 7) {
    throw Error("Expected root firstPort source graphID owner position sha256");
  }
  const server = new GraphServer(root, Number(port));
  try {
    console.log(
      await server.importLaunch({
        source,
        id,
        owner,
        head: Number(position),
        sha256,
      }),
    );
  } finally {
    await server.close();
  }
}
