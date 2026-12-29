import { DatabaseSync } from "node:sqlite";
import { fresh, isUuidRef, type UuidRefs } from "./uuid_refs.ts";
import { printData } from "./wire.ts";

const token = () => crypto.getRandomValues(new Uint8Array(32)).toHex();

// Operator-owned database shared by the two loopback personal hosts.
// The launch-v2 store knows these two authors. Account credentials are
// independent of the store's bootstrap room invitations.
export function register(name: string, port: number) {
  if (
    !["randall", "dan"].includes(name) || !Number.isInteger(port) ||
    port < 1024 || port > 65535
  ) throw Error("Expected randall or dan and a loopback port");
  const db = new DatabaseSync("accounts.sqlite");
  try {
    db.exec(`CREATE TABLE IF NOT EXISTS accounts(
      name TEXT PRIMARY KEY, token TEXT UNIQUE NOT NULL, port INTEGER UNIQUE NOT NULL,
      graph TEXT UNIQUE, cert TEXT);
    CREATE TABLE IF NOT EXISTS projects(
      id TEXT PRIMARY KEY, owner TEXT NOT NULL REFERENCES accounts(name),
      guest TEXT NOT NULL REFERENCES accounts(name), conversation TEXT NOT NULL,
      token TEXT UNIQUE, revoked INTEGER NOT NULL DEFAULT 0, CHECK(owner != guest));
    CREATE TABLE IF NOT EXISTS changes(
      owner TEXT NOT NULL, request TEXT NOT NULL, selector TEXT NOT NULL,
      value TEXT NOT NULL, project TEXT REFERENCES projects(id), PRIMARY KEY(owner,request));
    CREATE UNIQUE INDEX IF NOT EXISTS current_share ON projects(owner,guest,conversation) WHERE revoked=0;`);
    db.prepare("INSERT INTO accounts(name,token,port) VALUES(?,?,?)").run(
      name,
      token(),
      port,
    );
  } finally {
    db.close();
  }
}

export function account(name: string) {
  const db = new DatabaseSync("accounts.sqlite", { readOnly: true });
  try {
    const row = db.prepare("SELECT port FROM accounts WHERE name=?").get(name);
    if (!row) throw Error("Register account first");
    return String(row.port);
  } finally {
    db.close();
  }
}

type Session = {
  id: string;
  guest: string;
  conversation: string;
  n: number;
  resume: boolean;
  messages: Map<number, number>;
};
export class Projects {
  private db = new DatabaseSync("accounts.sqlite");
  readonly peers = new Map<number, Session>();
  constructor(readonly owner: string, private refs: UuidRefs) {
    this.db.exec("PRAGMA busy_timeout=5000");
  }
  close() {
    this.db.close();
  }
  members() {
    const row = this.db.prepare("SELECT token FROM accounts WHERE name=?").get(
      this.owner,
    );
    if (!row) throw Error("Unknown account");
    return [[row.token, this.owner]];
  }
  listen(host: string, port: number, cert: string) {
    if (
      host !== "127.0.0.1" ||
      !this.db.prepare(
        "UPDATE accounts SET graph=?,cert=? WHERE name=? AND port=? AND (graph IS NULL OR graph=?)",
      ).run(this.refs.graphRef, cert, this.owner, port, this.refs.graphRef)
        .changes
    ) throw Error("Wrong personal host");
    const file = Deno.makeTempFileSync({ dir: this.owner });
    Deno.writeTextFileSync(
      file,
      printData({ host, port, cert, token: this.members()[0][0] }),
    );
    Deno.renameSync(file, this.owner + "/Personal.workloopgraph");
  }
  request(member: string, request: string, selector: string, value: string) {
    if (member !== this.owner) return null;
    const db = this.db;
    if (selector === "@graph_server--inbox--projects" && !value) {
      const rows = db.prepare(
        "SELECT owner,id,token IS NOT NULL AS accepted FROM projects WHERE guest=? AND revoked=0",
      ).all(member);
      return {
        summary: rows.map((r) =>
          r.owner + " " + r.id + (r.accepted ? " (accepted)" : "")
        ).join("\n") || "No invitations.",
      };
    }
    if (selector === "@graph_server--accept--project" && isUuidRef(value)) {
      const row = db.prepare(
        `UPDATE projects SET token=coalesce(token,?) WHERE guest=? AND id=? AND revoked=0
        RETURNING token,(SELECT port FROM accounts WHERE name=projects.owner) AS port,
        (SELECT cert FROM accounts WHERE name=projects.owner) AS cert`,
      ).get(token(), member, value);
      if (row) {
        return {
          rows: [{ name: "Project", id: value }],
          invitation: printData({
            host: "127.0.0.1",
            port: row.port,
            cert: row.cert,
            token: row.token,
          }),
        };
      }
    }
    const [guest, conversation, ...extra] = value.split("@");
    if (
      extra.length || !conversation || !isUuidRef(conversation) ||
      typeof this.refs.lookup("conversations", conversation) !== "number" ||
      guest === member
    ) return null;
    const sharing = selector === "@graph_server--share--project";
    if (!sharing && selector !== "@graph_server--revoke--project") return null;
    // A delayed retry must neither re-grant revoked access nor revoke a
    // newer invitation. Record each command with its original target.
    db.exec("BEGIN IMMEDIATE");
    try {
      const saved = db.prepare(
        "SELECT * FROM changes WHERE owner=? AND request=?",
      ).get(member, request);
      if (saved && (saved.selector !== selector || saved.value !== value)) {
        return null;
      }
      let original = saved?.project;
      if (!saved) {
        if (sharing) {
          db.prepare(
            `INSERT OR IGNORE INTO projects(id,owner,guest,conversation)
            SELECT ?,?,?,? WHERE EXISTS(SELECT 1 FROM accounts WHERE name=?)`,
          ).run("cwp://" + fresh(), member, guest, conversation, guest);
        }
        const row = db.prepare(
          "SELECT id FROM projects WHERE owner=? AND guest=? AND conversation=? AND revoked=0",
        ).get(member, guest, conversation);
        original = row?.id;
        if (sharing && !row) return null;
        if (!sharing && row) {
          db.prepare("UPDATE projects SET revoked=1,token=NULL WHERE id=?").run(
            row.id,
          );
        }
        db.prepare("INSERT INTO changes VALUES(?,?,?,?,?)").run(
          member,
          request,
          selector,
          value,
          row?.id ?? null,
        );
      }
      const row = db.prepare(
        "SELECT id FROM projects JOIN changes ON project=id WHERE changes.owner=? AND request=? AND revoked=0",
      ).get(member, request);
      db.exec("COMMIT");
      if (!sharing) {
        const current = db.prepare(
          "SELECT id FROM projects WHERE owner=? AND guest=? AND conversation=? AND revoked=0",
        ).get(member, guest, conversation);
        if (current) {
          return {
            summary: "A newer invitation exists. Retry with a new request.",
          };
        }
        if (!original) {
          return {
            summary: "No active invitation for " + guest +
              " in this conversation.",
          };
        }
        return { summary: "Access removed for " + guest + "." };
      }
      return row
        ? { summary: "Invited " + guest + ". Project " + row.id }
        : null;
    } finally {
      if (db.isTransaction) db.exec("ROLLBACK");
    }
  }
  login(key: string, resume: boolean) {
    const row = this.db.prepare(
      "SELECT id,guest,conversation FROM projects WHERE owner=? AND token=? AND revoked=0",
    ).get(this.owner, key);
    if (!row) return;
    const conversation = String(row.conversation);
    const n = this.refs.lookup("conversations", conversation);
    if (typeof n === "number") {
      return {
        id: String(row.id),
        guest: String(row.guest),
        conversation,
        n,
        resume,
        messages: new Map<number, number>(),
      };
    }
  }
  active(session: Session) {
    return !!this.db.prepare(
      "SELECT 1 FROM projects WHERE id=? AND owner=? AND guest=? AND conversation=? AND revoked=0 AND token IS NOT NULL",
    ).get(session.id, this.owner, session.guest, session.conversation);
  }
  // Private store keys, source links, attachment handles and work details
  // never cross the projection. Each session numbers its own visible posts.
  message(session: Session, row: unknown[], receipt: string | null) {
    const [author, text, , ref] = row;
    if (!Array.isArray(ref) || ref[1] !== "message") {
      throw Error("Invalid post");
    }
    const key = ref[2];
    const local = session.messages.get(key) ?? session.messages.size + 1;
    session.messages.set(key, local);
    return [
      "message",
      ["launch", "message", local],
      author,
      text,
      null,
      receipt,
      1,
      row[5],
      null,
      null,
      null,
      null,
      this.refs.ref("messages", key),
    ];
  }
}
