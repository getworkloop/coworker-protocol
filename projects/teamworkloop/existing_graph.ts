import { DatabaseSync } from "node:sqlite";
import { join } from "node:path";

// One private, operator-supplied registration per supervised host.
// Deliberately omit setup, public file serving and automatic ID assignment.
export function existingGraph(text: string) {
  const { room, files, base, database, port } = JSON.parse(text);
  for (const dir of [room, files]) {
    if (
      typeof dir !== "string" || !dir.startsWith("/") ||
      !Deno.lstatSync(dir).isDirectory || Deno.realPathSync(dir) !== dir
    ) throw Error("Expected canonical existing room and workspace directories");
  }
  if (Deno.statSync(room).mode! & 0o077) throw Error("Expected a private room");
  if (
    room === files || room.startsWith(files + "/") ||
    files.startsWith(room + "/") || room === "/" || files === "/"
  ) throw Error("Separate private room and workspace required");
  if (
    !Number.isInteger(port) || port < 1024 || port > 65535 ||
    typeof base !== "string" || !base || typeof database !== "string" ||
    !/^[a-z0-9-]+\.sqlite$/.test(database)
  ) throw Error("Invalid existing graph registration");
  return {
    room,
    files,
    base,
    port,
    database,
    checkIdentity() {
      const id = join(room, "graph-base");
      if (
        !Deno.lstatSync(id).isFile || Deno.readTextFileSync(id).trim() !== base
      ) throw Error("Expected saved graph identity");
    },
    checkStore(selected: string) {
      if (
        selected !== join(room, database) || !Deno.lstatSync(selected).isFile
      ) throw Error("Unexpected graph store");
      const db = new DatabaseSync(selected, { readOnly: true });
      try {
        if (
          !db.prepare("SELECT position FROM log ORDER BY position DESC LIMIT 1")
            .get()
        ) throw Error("Empty graph log");
      } finally {
        db.close();
      }
    },
  };
}

// Validate the whole inventory before launching any worker.
export function inventory(paths: string[], home: string | undefined) {
  if (!paths.length) throw Error("Expected existing graph registrations");
  if (!home?.startsWith("/") || !Deno.statSync(home).isDirectory) {
    throw Error("Expected an existing Codex home");
  }
  const privatePaths = [
    Deno.realPathSync(home),
    ...paths.map((path) => {
      if (
        !Deno.lstatSync(path).isFile || Deno.statSync(path).mode! & 0o077
      ) throw Error("Expected a private registration file");
      return Deno.realPathSync(path);
    }),
  ];
  const ids = new Set<string>(), ports = new Set<number>();
  const directories: string[] = [];
  return paths.map((path) => {
    const graph = existingGraph(Deno.readTextFileSync(path));
    const { room, files, base, port } = graph;
    if (privatePaths.some((p) => p === files || p.startsWith(files + "/"))) {
      throw Error("Keep registrations and Codex home outside workspaces");
    }
    if (ids.has(base) || ports.has(port)) {
      throw Error("Duplicate graph ID or port");
    }
    ids.add(base);
    ports.add(port);
    for (const dir of [room, files]) {
      if (
        directories.some((d) =>
          d === dir || d.startsWith(dir + "/") || dir.startsWith(d + "/")
        )
      ) {
        throw Error("Overlapping graph directories");
      }
      directories.push(dir);
    }
    graph.checkIdentity();
    return graph;
  });
}
