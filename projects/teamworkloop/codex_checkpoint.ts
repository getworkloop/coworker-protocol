type Thread = { id: string; through: number; reply?: string; protocol?: "cwr" };

// Keep the cursor with the room. Codex owns the transcript.
function path(folder: string, room: number) {
  return folder + "/codex-" + room + ".json";
}
export function checkpoint(folder: string, room: number): Thread | undefined {
  try {
    return JSON.parse(Deno.readTextFileSync(path(folder, room)));
  } catch (e) {
    if (!(e instanceof Deno.errors.NotFound)) throw e;
  }
}
export function commit(folder: string, room: number, state: Thread) {
  const file = path(folder, room);
  Deno.writeTextFileSync(file + ".tmp", JSON.stringify(state));
  Deno.renameSync(file + ".tmp", file);
}
