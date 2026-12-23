import { DatabaseSync } from "node:sqlite";
import type { Capability } from "./mod.ts";

// One trusted graph per file. Match projects/rbel-log's signed 64-bit cursors.
export function sqliteLog(path: string): Capability {
  const db = new DatabaseSync(path);
  let closed = false;
  try {
    db.exec(`PRAGMA busy_timeout=5000;
      PRAGMA synchronous=FULL;
      CREATE TABLE IF NOT EXISTS log(position INTEGER PRIMARY KEY, entry TEXT NOT NULL) STRICT;`);
    // Deno's SQLite text reader stops at NUL. Read the complete UTF-8 bytes
    // without changing the TEXT column shared with the native host.
    const decoder = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true });
    const next = db.prepare(
      "SELECT CAST(position AS TEXT) AS cursor,CAST(entry AS BLOB) AS entry FROM log WHERE position > CAST(? AS INTEGER) ORDER BY position LIMIT 1",
    );
    const append = db.prepare(`INSERT INTO log(position,entry)
      SELECT CAST(? AS INTEGER)+1,? WHERE (SELECT coalesce(max(position),0) FROM log)=CAST(? AS INTEGER)
      RETURNING CAST(position AS TEXT) AS cursor`);
    const log: Capability = async (input) => {
      if (
        !Array.isArray(input) || !input.every((x) => typeof x === "string") ||
        !/^\d+$/.test(input[1]) || BigInt(input[1]) > 9223372036854775807n
      ) throw Error("Invalid log request");
      const [op, pos, entry] = input;
      if (op === "append" && input.length === 3) {
        // Finish the entire statement (including the implicit commit) before returning.
        return append.all(pos, entry, pos)[0]?.cursor ?? "stale";
      }
      if ((op !== "read" && op !== "follow") || input.length !== 2) {
        throw Error("Invalid log request");
      }
      while (!closed) {
        const row = next.get(pos);
        if (row) return [row.cursor, decoder.decode(row.entry as Uint8Array)];
        if (op === "read") return null;
        await new Promise((resolve) => setTimeout(resolve, 20));
      }
      throw Error("Log closed");
    };
    log.close = () => {
      if (!closed) {
        closed = true;
        db.close();
      }
      return Promise.resolve();
    };
    return log;
  } catch (error) {
    db.close();
    throw error;
  }
}
