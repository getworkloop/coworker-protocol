import { createHash } from "node:crypto";
import { DatabaseSync } from "node:sqlite";
import { snapshotDetails } from "./status.ts";

function check(condition: boolean) {
  if (!condition) throw Error("Unexpected snapshot status");
}

Deno.test("operator reports freshness, failures and startup independently", () => {
  const home = Deno.makeTempDirSync();
  const prior = Deno.env.get("HOME");
  try {
    Deno.env.set("HOME", home);
    const room = home + "/room", release = home + "/release";
    const name = createHash("sha256").update(room + "\0" + release).digest(
      "hex",
    );
    const cache = home + "/.teamworkloop-launch-host/snapshots/" + name;
    Deno.mkdirSync(cache, { recursive: true });
    Deno.mkdirSync(room);
    const db = new DatabaseSync(room + "/launch-v4.sqlite");
    try {
      db.exec(
        "create table log(position integer primary key); insert into log values(16)",
      );
    } finally {
      db.close();
    }
    const info = () => snapshotDetails(room, release, "restored");
    check(info().state === "missing" && info().startup === "restored");
    const now = Math.floor(Date.now() / 1000);
    for (const f of ["key", "state"]) {
      Deno.writeTextFileSync(cache + "/" + f, "SECRET");
    }
    Deno.writeTextFileSync(
      cache + "/verified.json",
      JSON.stringify({ built: now - 20, position: 12, files: ["SECRET"] }),
    );
    Deno.writeTextFileSync(
      cache + "/refresh.json",
      JSON.stringify({
        status: "failed",
        finished: now - 2,
        lastFailure: now - 2,
        failures: 2,
        error: "SECRET",
      }),
    );
    const s = info();
    check(
      s.state === "present" && s.head === 16 && s.position === 12 &&
        s.outstandingEntries === 4,
    );
    check(
      s.ageSeconds !== null && s.ageSeconds >= 20 &&
        s.lastFailureAgeSeconds !== null && s.lastFailureAgeSeconds >= 2,
    );
    check(
      s.refresh === "failed" && s.consecutiveFailures === 2 &&
        !JSON.stringify(s).includes("SECRET"),
    );
    check(snapshotDetails(room, release, undefined).startup === "unknown");
    check(snapshotDetails(room, release, "replay").startup === "replay");
    check(snapshotDetails(room, release + "2", undefined).state === "missing");
    Deno.writeTextFileSync(cache + "/verified.json", "{");
    check(info().state === "invalid" && info().outstandingEntries === null);
    Deno.writeTextFileSync(cache + "/disabled", "");
    check(info().state === "disabled");
  } finally {
    if (prior === undefined) Deno.env.delete("HOME");
    else Deno.env.set("HOME", prior);
    Deno.removeSync(home, { recursive: true });
  }
});
