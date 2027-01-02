type IntentPosition = [
  conversation: number,
  revision: number,
  editor: string,
] | [];
export type IntentPositions = [local: IntentPosition, parent: IntentPosition];
type Thread = {
  // Stored with the provider thread, scoped by the graph folder and coworker/room key.
  intent?: {
    graph: string;
    positions: ([] | [conversation: number, revision: number])[];
  };
  id: string;
  through: number;
  reply?: string;
  protocol?: "cwr";
  tools?: string;
};

// Use the date of the last change to create--hosted-tools.
export function toolVersion(
  actions: boolean,
  coordination = false,
  uuid = Deno.env.get("TEAMWORKLOOP_UUID_REFS") !== "0",
) {
  const version = (uuid ? "uuid-refs-2" : "discovery-2026-12-27") +
    (coordination ? "+coordination-2026-12-30" : "") +
    (uuid && coordination && Deno.env.get("TEAMWORKLOOP_INTENTS") === "1"
      ? "+intents-1"
      : "");
  return actions ? version + "+actions" : version;
}

// Let the worker recover a cached reply or reject a stale request before
// replacing any thread. Silent posts can wait in the graph until a mention.
export function deliveryPlan(
  state: Thread | undefined,
  source: number,
  actions: boolean,
  coordination = false,
) {
  if (
    state &&
    (state.protocol !== "cwr" ||
      state.tools !== toolVersion(actions, coordination))
  ) {
    if (source === 0) return [state.through, "defer"];
    if (source > state.through) return [0, "upgrade"];
  }
  return [state?.through ?? 0, "resume"];
}

// Keep the cursor with the room. Codex owns the transcript.
function path(folder: string, room: number | string) {
  return folder + "/codex-" + room + ".json";
}
export function checkpoint(
  folder: string,
  room: number | string,
): Thread | undefined {
  try {
    return JSON.parse(Deno.readTextFileSync(path(folder, room)));
  } catch (e) {
    if (!(e instanceof Deno.errors.NotFound)) throw e;
  }
}
function write(file: string, state: Thread) {
  Deno.writeTextFileSync(file + ".tmp", JSON.stringify(state));
  Deno.renameSync(file + ".tmp", file);
}

export function commit(
  folder: string,
  room: number | string,
  state: Thread,
  previous?: Thread,
) {
  const file = path(folder, room);
  if (previous) write(file + ".previous", previous);
  write(file, state);
}
