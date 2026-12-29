import type { DatabaseSync } from "node:sqlite";

export type Organization = string[][];

// A missing row denotes Playground, including rooms created before packs.
// Keep the reservation and its immutable initial resources in one commit.
export class Organizations {
  constructor(private db: DatabaseSync) {
    db.exec(`CREATE TABLE IF NOT EXISTS organizations (
      slot INTEGER PRIMARY KEY REFERENCES rooms(slot),
      name TEXT NOT NULL, resources TEXT NOT NULL)`);
  }

  name(slot: number) {
    return this.db.prepare("SELECT name FROM organizations WHERE slot=?")
      .get(slot)?.name ?? "Playground";
  }

  resources(slot: number): Organization | undefined {
    const row = this.db.prepare(
      "SELECT resources FROM organizations WHERE slot=?",
    ).get(slot);
    if (row) return JSON.parse(String(row.resources));
  }

  reserve(
    owner: string,
    request: string,
    port: number,
    name: string,
    resources?: Organization,
  ) {
    this.db.exec("BEGIN IMMEDIATE");
    try {
      const room = this.db.prepare(`INSERT INTO rooms(owner,request,port)
        SELECT ?,?,coalesce(max(port)+1,?) FROM rooms RETURNING *`).get(
        owner,
        request,
        port,
      )!;
      if (resources) {
        this.db.prepare(
          "INSERT INTO organizations(slot,name,resources) VALUES (?,?,?)",
        )
          .run(room.slot, name, JSON.stringify(resources));
      }
      this.db.exec("COMMIT");
      return room;
    } catch (error) {
      this.db.exec("ROLLBACK");
      throw error;
    }
  }
}
