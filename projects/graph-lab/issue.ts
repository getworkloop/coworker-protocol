import { DatabaseSync } from "node:sqlite";
import { createHash, randomBytes } from "node:crypto";
export function issue(dir: string) {
  const db = new DatabaseSync(dir + "/personal-v2.sqlite", { open: true });
  try {
    const code = randomBytes(32).toString("base64url");
    db.prepare("INSERT INTO enrollment VALUES(?,?)").run(
      createHash("sha256").update(code).digest("hex"),
      Date.now() + 900000,
    );
    return code;
  } finally {
    db.close();
  }
}
if (import.meta.main) {
  const [dir, out] = Deno.args;
  Deno.writeTextFileSync(out, issue(dir), { mode: 0o600, createNew: true });
}
