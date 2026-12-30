// Loopback host adapter with opt-in pinned lab HTTPS. Mount before static assets, outside the data directory.
import { DatabaseSync } from "node:sqlite";
import { Buffer } from "node:buffer";
import { createHash, generateKeyPairSync, sign } from "node:crypto";
import {
  generateAuthenticationOptions,
  generateRegistrationOptions,
  verifyAuthenticationResponse,
  verifyRegistrationResponse,
} from "npm:@simplewebauthn/server@14.2.1";

const token = () =>
  Buffer.from(crypto.getRandomValues(new Uint8Array(32))).toString("base64url");
function newRoot() {
  const keys = generateKeyPairSync("ed25519");
  const raw = Buffer.from(
    keys.publicKey.export({ format: "jwk" }).x!,
    "base64url",
  );
  return {
    principal: "cwp://personal.local/ed25519/" + raw.toString("hex"),
    secret: keys.privateKey.export({ type: "pkcs8", format: "pem" }).toString(),
  };
}
type Session = {
  guestSecret?: string;
  binding: string;
  principal: string;
  deviceRef: string;
  abort: AbortController;
  expires: number;
  timer: ReturnType<typeof setTimeout>;
};
type Ticket = {
  op: string;
  enrollment?: string;
  proof?: string;
  challenge: string;
  handle: string;
  owner?: Session;
  until: number;
};
const json = (data: unknown, status = 200, cookie?: string) =>
  Response.json(data, {
    status,
    headers: {
      "Cache-Control": "no-store",
      ...(cookie ? { "Set-Cookie": cookie } : {}),
    },
  });
const denied = () => json({ error: "Denied" }, 403);

export function createIdentity(
  { dataDir, origin, provisional = false }: {
    dataDir: string;
    origin: string;
    provisional?: boolean;
  },
) {
  const url = new URL(origin);
  const rpID = url.hostname;
  if (
    url.origin !== origin ||
    !(url.protocol === "http:" && ["localhost", "127.0.0.1"].includes(rpID) ||
      url.protocol === "https:" && origin === Deno.env.get("GRAPH_LAB_ORIGIN"))
  ) throw Error("Unexpected controller origin");
  Deno.mkdirSync(dataDir, { recursive: true, mode: 0o700 });
  if ((Deno.statSync(dataDir).mode! & 0o077) !== 0) {
    throw Error("Use a private identity directory (0700)");
  }
  const lock = Deno.openSync(dataDir + "/controllers.lock", {
    create: true,
    write: true,
  });
  lock.lockSync(true);
  const db = new DatabaseSync(dataDir + "/personal-v2.sqlite");
  db.exec(`
 CREATE TABLE IF NOT EXISTS enrollment(digest TEXT PRIMARY KEY, expires INTEGER NOT NULL);
 CREATE TABLE IF NOT EXISTS roots(principal TEXT PRIMARY KEY,secret TEXT NOT NULL, handle TEXT UNIQUE NOT NULL);
 CREATE TABLE IF NOT EXISTS controllers(
 id TEXT PRIMARY KEY,device TEXT UNIQUE, principal TEXT REFERENCES roots(principal),
 pub BLOB NOT NULL, counter INTEGER, proven INTEGER DEFAULT 0, retired INTEGER DEFAULT 0);
 CREATE INDEX IF NOT EXISTS owners ON controllers(principal,retired);
 CREATE TABLE IF NOT EXISTS relying_party(singleton INTEGER PRIMARY KEY CHECK(singleton=1), origin TEXT);
 `);
  db.prepare("INSERT OR IGNORE INTO relying_party VALUES(1,?)").run(origin);
  if (db.prepare("SELECT origin FROM relying_party").get()?.origin !== origin) {
    db.close();
    lock.close();
    throw Error("Reopen with the original origin");
  }
  const tickets = new Map<string, Ticket>(),
    sessions = new Map<string, Session>();
  const lab = url.protocol === "https:";
  const scope = provisional ? "first" : "personal";
  const name = lab ? "__Host-" + scope : scope + "_" + url.port;
  const cookie = (id: string, seconds: number) =>
    `${name}=${id}; HttpOnly; SameSite=Strict; Path=/; Max-Age=${seconds}${
      lab ? "; Secure" : ""
    }`;
  let closed = false;
  function drop(id: string) {
    const s = sessions.get(id);
    if (s) {
      sessions.delete(id);
      clearTimeout(s.timer);
      s.abort.abort();
    }
  }
  function current(req: Request, requireBinding = true) {
    const id =
      req.headers.get("cookie")?.split(/; */).find((v) =>
        v.startsWith(name + "=")
      )?.slice(name.length + 1) ?? "";
    const s = sessions.get(id);
    if (s && s.expires <= Date.now()) {
      drop(id);
      return;
    }
    // A cookie changes across all tabs. Only the tab that completed this
    // login can pair its in-memory binding with the HttpOnly session.
    if (
      s &&
      (!requireBinding || req.headers.get("x-session-binding") === s.binding)
    ) return { id, s };
  }
  function valid(req: Request) {
    return !closed && new URL(req.url).origin === origin &&
      (req.headers.get("origin") === origin ||
        (["GET", "HEAD"].includes(req.method) && !req.headers.has("origin") &&
          req.headers.get("sec-fetch-site") === "same-origin"));
  }
  function start(
    principal: string,
    deviceRef: string,
    credentialId?: string,
    guestSecret?: string,
  ) {
    const binding = token(), id = token();
    sessions.set(id, {
      binding,
      principal,
      deviceRef,
      guestSecret,
      abort: new AbortController(),
      expires: Date.now() + 900000,
      timer: setTimeout(() => drop(id), 900000),
    });
    return json(
      {
        principal,
        deviceRef,
        binding,
        credentialId,
        provisional: !!guestSecret,
      },
      200,
      cookie(id, 900),
    );
  }
  function authenticatePersonal(req: Request) {
    const s = valid(req) ? current(req)?.s : undefined;
    return s
      ? {
        principal: s.principal,
        deviceRef: s.deviceRef,
        signal: s.abort.signal,
        provisional: !!s.guestSecret,
      }
      : null;
  }
  function authenticate(req: Request) {
    const user = authenticatePersonal(req);
    if (!user || user.provisional) return null;
    const { principal, deviceRef, signal } = user;
    return { principal, deviceRef, signal };
  }
  function controllers(principal: string) {
    return db.prepare(
      "SELECT device FROM controllers WHERE principal=? AND retired=0",
    ).all(principal).map((r) => String(r.device));
  }
  async function handle(req: Request) {
    try {
      if (!valid(req)) return denied();
      const path = new URL(req.url).pathname;
      if (req.method === "GET" && path === "/identity/me") {
        const s = current(req)?.s;
        return s
          ? json({
            principal: s.principal,
            deviceRef: s.deviceRef,
            provisional: !!s.guestSecret,
            controllers: controllers(s.principal),
          })
          : json({}, 401);
      }
      if (
        req.method !== "POST" ||
        req.headers.get("content-type")?.split(";")[0] !== "application/json"
      ) return denied();
      const body = await req.json();
      const auth = current(req);
      if (closed) return denied();
      if (path === "/identity/guest" && provisional) {
        if (current(req, false) || sessions.size >= 1024) return denied();
        // Keep the root private until the controller proves possession.
        const root = newRoot();
        return start(root.principal, token(), undefined, root.secret);
      }
      if (path === "/identity/logout") {
        if (!auth) return denied();
        drop(auth.id);
        return json({}, 200, cookie("", 0));
      }
      if (path === "/identity/retire") {
        if (!auth || auth.s.guestSecret || typeof body.deviceRef !== "string") {
          return denied();
        }
        const result = db.prepare(
          `UPDATE controllers SET retired=1 WHERE principal=? AND device=? AND retired=0
 AND EXISTS(SELECT 1 FROM controllers WHERE principal=? AND device<>? AND retired=0 AND proven=1)`,
        ).run(
          auth.s.principal,
          body.deviceRef,
          auth.s.principal,
          body.deviceRef,
        );
        if (!result.changes) return denied();
        for (const [id, s] of sessions) {
          if (s.deviceRef === body.deviceRef) drop(id);
        }
        return json({});
      }
      const route = /^\/identity\/(create|login|add|claim)\/(options|verify)$/
        .exec(
          path,
        );
      if (!route) return denied();
      const [, op, step] = route;
      const claim = op === "claim";
      const owner = op === "add" || claim ? auth?.s : undefined;
      if (claim && (!provisional || !owner?.guestSecret)) return denied();
      if (op === "add" && (!owner || owner.guestSecret)) return denied();
      if (step === "options") {
        for (const [k, t] of tickets) {
          if (t.until <= Date.now()) tickets.delete(k);
        }
        if (tickets.size >= 256) return denied();
        let enrollment: string | undefined;
        if (lab && (op === "create" || claim)) {
          if (typeof body.code !== "string") return denied();
          enrollment = createHash("sha256").update(body.code).digest("hex");
          if (
            !db.prepare("SELECT 1 FROM enrollment WHERE digest=? AND expires>?")
              .get(enrollment, Date.now())
          ) return denied();
        }
        const handle = owner && !claim
          ? String(
            db.prepare("SELECT handle FROM roots WHERE principal=?").get(
              owner.principal,
            )!.handle,
          )
          : token();
        const options = op === "login"
          ? await generateAuthenticationOptions({
            rpID,
            userVerification: "required",
          })
          : await generateRegistrationOptions({
            rpID,
            rpName: "Local personal graph",
            userName: "Graph " + handle.slice(0, 10),
            userID: new Uint8Array(Buffer.from(handle, "base64url")),
            supportedAlgorithmIDs: [-7],
            authenticatorSelection: {
              residentKey: "required",
              userVerification: "required",
            },
            excludeCredentials: owner
              ? db.prepare("SELECT id FROM controllers WHERE principal=?").all(
                owner.principal,
              ).map((r) => ({ id: String(r.id) }))
              : [],
          });
        const proof = claim
          ? await generateAuthenticationOptions({
            rpID,
            userVerification: "required",
          })
          : undefined;
        const ticket = token();
        tickets.set(ticket, {
          op,
          enrollment,
          challenge: options.challenge,
          proof: proof?.challenge,
          handle,
          owner,
          until: Date.now() + 60000,
        });
        return json({ ticket, options, proof });
      }
      const { ticket, response } = body;
      const t = tickets.get(ticket);
      tickets.delete(ticket);
      const live = () =>
        !closed && t && t.until > Date.now() &&
        (!owner || current(req)?.s === owner);
      if (!t || t.op !== op || t.owner !== owner || !live()) return denied();
      const check = {
        expectedChallenge: t.challenge,
        expectedRPID: rpID,
        expectedOrigin: origin,
        requireUserVerification: true,
        response,
      };
      const client = JSON.parse(
        Buffer.from(response.response.clientDataJSON, "base64url").toString(),
      );
      if (client.crossOrigin || client.topOrigin) return denied();
      if (op === "login") {
        const row = db.prepare(
          "SELECT c.*,r.handle FROM roots r JOIN controllers c USING(principal) WHERE r.handle=? AND c.id=? AND c.retired=0",
        ).get(response.response.userHandle, response.id);
        if (!row || row.handle !== response.response.userHandle) {
          return denied();
        }
        const result = await verifyAuthenticationResponse({
          ...check,
          credential: {
            id: response.id,
            publicKey: new Uint8Array(row.pub as Uint8Array),
            counter: Number(row.counter),
          },
        });
        if (!result.verified || !live()) return denied();
        const update = db.prepare(
          "UPDATE controllers SET counter=?,proven=1 WHERE id=? AND counter=? AND retired=0",
        ).run(result.authenticationInfo.newCounter, response.id, row.counter);
        if (!update.changes) return denied();
        const previous = current(req, false);
        if (previous) drop(previous.id);
        return start(String(row.principal), String(row.device), response.id);
      }
      const result = await verifyRegistrationResponse({
        ...check,
        supportedAlgorithmIDs: [-7],
      });
      if (!result.verified || !live()) return denied();
      const c = result.registrationInfo.credential;
      let counter = c.counter;
      if (claim) {
        // No enrollment or ownership change on an unproven registration.
        const assertion = body.assertion;
        if (
          !t.proof || assertion.id !== c.id ||
          assertion.response.userHandle !== t.handle
        ) return denied();
        const client = JSON.parse(
          Buffer.from(assertion.response.clientDataJSON, "base64url")
            .toString(),
        );
        if (client.crossOrigin || client.topOrigin) return denied();
        const proof = await verifyAuthenticationResponse({
          ...check,
          response: assertion,
          expectedChallenge: t.proof,
          credential: c,
        });
        if (!proof.verified || !live()) return denied();
        counter = proof.authenticationInfo.newCounter;
      }
      const deviceRef = token();
      const root = !owner ? newRoot() : undefined;
      const principal = owner?.principal ?? root!.principal;
      db.exec("BEGIN IMMEDIATE");
      try {
        if (!owner || claim) {
          if (
            lab &&
            (!t.enrollment ||
              !db.prepare("DELETE FROM enrollment WHERE digest=? AND expires>?")
                .run(t.enrollment, Date.now()).changes)
          ) throw Error("Enrollment unavailable");
          db.prepare("INSERT INTO roots VALUES(?,?,?)").run(
            principal,
            owner?.guestSecret ?? root!.secret,
            t.handle,
          );
        }
        db.prepare(
          "INSERT INTO controllers(id,device,principal,pub,counter,proven) VALUES(?,?,?,?,?,?)",
        ).run(c.id, deviceRef, principal, c.publicKey, counter, Number(claim));
        db.exec("COMMIT");
      } catch (e) {
        db.exec("ROLLBACK");
        throw e;
      }
      if (claim) {
        drop(auth!.id);
        return start(principal, deviceRef, c.id);
      }
      return json({ principal, deviceRef, credentialId: c.id });
    } catch {
      return denied();
    }
  }
  // Host-only. The accepting graph supplies both audience and one-time challenge.
  function proveJoin(req: Request, team: string, nonce: string) {
    const user = authenticate(req);
    if (!user || req.method !== "POST") throw Error("Denied");
    const { principal } = user;
    const key = db.prepare("SELECT secret FROM roots WHERE principal=?").get(
      principal,
    );
    if (!key) throw Error("Denied");
    const message = Buffer.from(
      JSON.stringify(["cwp.local.join.v1", team, nonce, principal]),
    );
    return {
      principal,
      signature: sign(null, message, String(key.secret)).toString("base64url"),
    };
  }
  return {
    handle,
    authenticate,
    authenticatePersonal,
    proveJoin,
    close() {
      if (closed) return;
      closed = true;
      tickets.clear();
      for (const id of sessions.keys()) drop(id);
      db.close();
      lock.close();
    },
  };
}
