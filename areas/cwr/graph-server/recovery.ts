import { createHash } from "node:crypto";
import { join } from "node:path";
import { DatabaseSync } from "node:sqlite";

export type Registration = {
  id: string;
  owner: string;
  request: string;
  port: number;
  organization?: { name: string; resources: string };
  lifecycle: { action: string; request: string }[];
};

export function bundle(root: string, id: string, key: string) {
  return join(root, "backup-" + id.slice(6) + "-" + key);
}

function directory(path: string) {
  const stat = Deno.lstatSync(path);
  if (!stat.isDirectory || stat.uid !== Deno.uid() || stat.mode! & 0o077) {
    throw Error("Expected private directory");
  }
}

function regular(path: string) {
  const stat = Deno.lstatSync(path);
  if (!stat.isFile || stat.nlink !== 1) throw Error("Expected regular file");
  return stat;
}

// Never interpret paths from metadata. Walk only real directories and bind
// each relative name, type and file digest to the registration.
function copyTree(
  source: string,
  dest: string,
  hash: ReturnType<typeof createHash>,
) {
  if (!Deno.lstatSync(source).isDirectory) throw Error("Expected directory");
  const entries = Array.from(Deno.readDirSync(source), (e) => e.name).sort();
  hash.update(JSON.stringify(entries));
  for (const name of entries) {
    const from = join(source, name), to = join(dest, name);
    if (Deno.lstatSync(from).isDirectory) {
      Deno.mkdirSync(to, { mode: 0o700 });
      hash.update("d");
      copyTree(from, to, hash);
    } else {
      regular(from);
      Deno.copyFileSync(from, to);
      Deno.chmodSync(to, 0o600);
      using file = Deno.openSync(to);
      const digest = createHash("sha256");
      const buffer = new Uint8Array(65536);
      for (;;) {
        const n = file.readSync(buffer);
        if (n === null) break;
        digest.update(buffer.subarray(0, n));
      }
      hash.update("f").update(digest.digest());
    }
  }
}

function validate(room: string, id: string) {
  for (
    const name of [
      "launch.sqlite",
      "host.key",
      "host.pem",
      "randall.invite",
      "dan.invite",
    ]
  ) {
    if (!regular(join(room, name)).size) throw Error("Incomplete room");
  }
  if (Deno.readTextFileSync(join(room, "uuid-graph")) !== id) {
    throw Error("Graph identity mismatch");
  }
  const db = new DatabaseSync(join(room, "launch.sqlite"), { readOnly: true });
  try {
    if (
      db.prepare("PRAGMA quick_check").get()?.quick_check !== "ok" ||
      db.prepare("SELECT root FROM uuid_identity WHERE singleton=1").get()
          ?.root !== id
    ) {
      throw Error("Invalid graph store");
    }
  } finally {
    db.close();
  }
}

export function save(
  path: string,
  room: string,
  files: string,
  key: string,
  registration: Registration,
) {
  directory(room);
  directory(files);
  const lock = join(room, "host.lock");
  regular(lock);
  using writer = Deno.openSync(lock, { append: true });
  if (!writer.tryLockSync(true)) throw Error("Room still hosted");
  Deno.mkdirSync(path, { mode: 0o700 });
  try {
    const header = JSON.stringify({
      version: registration.organization ? 2 : 1,
      key,
      ...registration,
    });
    const hash = createHash("sha256").update(header);
    for (const [name, source] of [["room", room], ["files", files]]) {
      const dest = join(path, name);
      Deno.mkdirSync(dest, { mode: 0o700 });
      copyTree(source, dest, hash);
    }
    validate(join(path, "room"), registration.id);
    Deno.writeTextFileSync(
      join(path, "registration.json"),
      JSON.stringify({ header, sha256: hash.digest("hex") }),
      { mode: 0o600, createNew: true },
    );
  } catch (e) {
    Deno.removeSync(path, { recursive: true });
    throw e;
  }
}

export function ownedBackup(
  path: string,
  id: string,
  key: string,
  owner: string,
) {
  try {
    directory(path);
    const meta = join(path, "registration.json");
    if (regular(meta).mode! & 0o077) return;
    const { header, sha256 } = JSON.parse(Deno.readTextFileSync(meta));
    const registration = JSON.parse(header);
    if (
      registration.version === (registration.organization ? 2 : 1) &&
      registration.key === key &&
      registration.id === id && registration.owner === owner
    ) {
      return {
        header: String(header),
        sha256: String(sha256),
        registration: registration as Registration,
      };
    }
  } catch {
    // Missing, malformed and other owners' registrations are indistinguishable.
  }
}

export function recover(
  path: string,
  room: string,
  files: string,
  backup: NonNullable<ReturnType<typeof ownedBackup>>,
  register: () => void,
) {
  const created: string[] = [];
  try {
    const hash = createHash("sha256").update(backup.header);
    for (const [name, dest] of [["room", room], ["files", files]]) {
      Deno.mkdirSync(dest, { mode: 0o700 });
      created.push(dest);
      copyTree(join(path, name), dest, hash);
    }
    if (hash.digest("hex") !== backup.sha256) {
      throw Error("Backup integrity failure");
    }
    validate(room, backup.registration.id);
    register();
  } catch (e) {
    for (const dir of created) Deno.removeSync(dir, { recursive: true });
    throw e;
  }
}
