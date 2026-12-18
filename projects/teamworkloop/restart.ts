// The room lock is held from before opening the store until host exit.
// Only the local operator can send a transition over the control socket.
import { basename, resolve } from "node:path";
import { DatabaseSync } from "node:sqlite";

type Hold = {
  graph: string;
  database: string;
  release: string;
  instance: string;
  frozenPosition: number;
  nonce: string;
  drainId: number;
};

export function recovery(folder: string, db: string, managed: boolean) {
  const graph = Deno.realPathSync(folder);
  const marker = graph + "/restart.json";
  const release = Deno.realPathSync(resolve(import.meta.dirname!, "../.."));
  const database = basename(db);
  let hold: Hold | undefined;
  try {
    hold = JSON.parse(Deno.readTextFileSync(marker));
    if (
      !managed || !hold || hold.graph !== graph || hold.database !== database ||
      !Number.isSafeInteger(hold.frozenPosition) || hold.frozenPosition < 1 ||
      !hold.nonce || !Deno.lstatSync(db).isFile
    ) {
      throw Error("Invalid recovery marker or store");
    }
  } catch (e) {
    if (!(e instanceof Deno.errors.NotFound) || hold) throw e;
  }
  if (!managed) return;
  // Refuse a missing or truncated log before the store can initialize it.
  if (hold) {
    const log = new DatabaseSync(db, { readOnly: true });
    try {
      const head = log.prepare("SELECT max(position) AS head FROM log").get();
      if (head?.head !== hold.frozenPosition) {
        throw Error("Unexpected log head");
      }
    } finally {
      log.close();
    }
  }
  const current = () => Deno.realPathSync(graph + "/current");
  if (current() !== release || (Deno.statSync(graph).mode! & 0o077)) {
    throw Error("Expected the selected release and a private room");
  }
  return {
    release,
    database,
    get position() {
      return hold?.frozenPosition ?? 0;
    },
    probe(line: string) {
      const prefix = "probe " + hold?.nonce + " ";
      if (hold && line.startsWith(prefix + "desktop-v2 ")) {
        return line.slice(prefix.length);
      }
      return null;
    },
    transition(
      action: string,
      instance: string,
      drainId: number,
      state: string,
      position: number,
    ) {
      if (
        action === "seal" && state === "drained" && !hold &&
        current() === release
      ) {
        const record = {
          graph,
          database,
          release,
          instance,
          drainId,
          frozenPosition: position,
          nonce: crypto.randomUUID(),
        };
        // Publish the guard before acknowledging the switch. A partial
        // marker fails closed if this process dies during the write.
        using file = Deno.openSync(marker, {
          createNew: true,
          write: true,
          mode: 0o600,
        });
        let bytes = new TextEncoder().encode(JSON.stringify(record));
        while (bytes.length) bytes = bytes.subarray(file.writeSync(bytes));
        file.syncSync();
        hold = record;
        return "seal";
      }
      if (!hold || state !== "restarting" || position !== hold.frozenPosition) {
        return null;
      }
      if (action === "exit" && current() !== release) return "exit";
      if (action === "open" && current() === release) {
        Deno.removeSync(marker);
        hold = undefined;
        return "open";
      }
      return null;
    },
  };
}

export type Recovery = NonNullable<ReturnType<typeof recovery>>;

// A switch request is bound to a single observed drain. Keep untrusted
// socket data out of the interpreter and accept only a fixed-size ticket.
export async function readTicket(client: Deno.UnixConn) {
  const data = new Uint8Array(52);
  let offset = 0;
  while (offset < data.length) {
    const n = await client.read(data.subarray(offset));
    if (!n) throw Error("Incomplete ticket");
    offset += n;
  }
  const view = new DataView(data.buffer);
  return {
    instance: new TextDecoder().decode(data.subarray(0, 36)),
    drainId: view.getBigUint64(36),
    position: view.getBigUint64(44),
  };
}
