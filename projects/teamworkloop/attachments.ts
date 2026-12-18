import { DatabaseSync } from "node:sqlite";
import { createHash } from "node:crypto";

// Only metadata travels through the interpreter and the replay log. SQLite
// backup includes the immutable blobs in the same snapshot as the log.
// Keep byte counts decimal on the wire. Large numeric values are expensive
// to pack into RBel records. Desktop converts the count for GraphQL.
export type Manifest = [
  filename: string,
  mediaType: string,
  size: string,
  sha256: string,
][];
function digest(bytes: Uint8Array) {
  return createHash("sha256").update(bytes).digest("hex");
}
export class Attachments {
  constructor(private path: string) {}
  manifest(files: unknown, persist: boolean): Manifest {
    if (!Array.isArray(files) || !files.length || files.length > 16) {
      throw Error();
    }
    let total = 0;
    const rows = files.map((file) => {
      if (!Array.isArray(file) || file.length !== 3) throw Error();
      const [name, type, base64] = file;
      if (
        typeof name !== "string" || !name.trim() || name.length > 255 ||
        /[\p{C}]/u.test(name) ||
        typeof type !== "string" ||
        !/^[\w.+-]{1,64}\/[\w.+-]{1,64}$/.test(type) ||
        typeof base64 !== "string"
      ) throw Error();
      const bytes = Uint8Array.fromBase64(base64);
      total += bytes.length;
      if (
        !bytes.length || total > 10 * 1024 * 1024 || bytes.toBase64() !== base64
      ) throw Error();
      return { name, type, bytes, hash: digest(bytes) };
    });
    const manifest: Manifest = rows.map((
      { name, type, bytes, hash },
    ) => [name, type, String(bytes.length), hash]);
    if (!persist) return manifest;
    const db = new DatabaseSync(this.path);
    try {
      db.exec(
        "CREATE TABLE IF NOT EXISTS attachments(hash TEXT PRIMARY KEY, content BLOB NOT NULL)",
      );
      const insert = db.prepare(
        "INSERT OR IGNORE INTO attachments VALUES (?,?)",
      );
      for (const { hash, bytes } of rows) insert.run(hash, bytes);
      return manifest;
    } finally {
      db.close();
    }
  }
  read(hash: string) {
    const db = new DatabaseSync(this.path, { readOnly: true });
    try {
      const bytes = db.prepare("SELECT content FROM attachments WHERE hash=?")
        .get(hash)?.content;
      if (!(bytes instanceof Uint8Array) || digest(bytes) !== hash) {
        throw Error("Missing attachment");
      }
      return bytes.toBase64();
    } finally {
      db.close();
    }
  }
}
