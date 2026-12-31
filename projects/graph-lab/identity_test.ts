import { Buffer } from "node:buffer";
import assert from "node:assert/strict";
import { chromium } from "npm:playwright@1.60.0";
import { createIdentity } from "../../areas/cwr/graph-server/controllers/mod.ts";
import { issue } from "./issue.ts";

type User = { principal: string; provisional: boolean };
const origin = "https://identity.test";
const js = Deno.readTextFileSync(
  new URL(
    "../../areas/cwr/graph-server/controllers/browser.js",
    import.meta.url,
  ),
);

Deno.test("isolated provisional sessions, atomic claim and discoverable recovery", async () => {
  const dataDir = Deno.makeTempDirSync();
  const env = Deno.env.get("GRAPH_LAB_ORIGIN");
  Deno.env.set("GRAPH_LAB_ORIGIN", origin);
  const open = (provisional = true) =>
    createIdentity({ dataDir, origin, provisional });
  let identity = open();
  const browser = await chromium.launch();
  const fresh = async () => {
    const context = await browser.newContext();
    const page = await context.newPage();
    const client = await context.newCDPSession(page);
    await client.send("WebAuthn.enable");
    const auth = await client.send("WebAuthn.addVirtualAuthenticator", {
      options: {
        protocol: "ctap2",
        transport: "internal",
        hasResidentKey: true,
        hasUserVerification: true,
        isUserVerified: true,
        automaticPresenceSimulation: true,
      },
    });
    let last = new Request(origin);
    await context.route("**/*", async (route) => {
      const r = route.request();
      const path = new URL(r.url()).pathname;
      if (path === "/first/") {
        return route.fulfill({
          contentType: "text/html",
          body:
            '<script type=module>import * as api from "./browser.js"; window.api=api</script>',
        });
      }
      if (path === "/first/browser.js") {
        return route.fulfill({ contentType: "text/javascript", body: js });
      }
      if (!path.startsWith("/first/identity/")) return route.abort();
      last = new Request(origin + path.slice(6), {
        method: r.method(),
        headers: {
          origin: new URL(r.frame().url()).origin,
          ...await r.allHeaders(),
        },
        body: r.postData(),
      });
      const res = await identity.handle(last.clone());
      await route.fulfill({
        status: res.status,
        headers: Object.fromEntries(res.headers),
        body: await res.text(),
      });
    });
    await page.goto(origin + "/first/");
    return {
      page,
      client,
      auth,
      last: () => last,
      resume: () => page.evaluate<User>("api.resume()"),
    };
  };
  try {
    const a = await fresh(), b = await fresh();
    const guest = await a.resume(), other = await b.resume();
    assert(guest.provisional && other.provisional);
    assert.notEqual(guest.principal, other.principal);
    await a.page.reload();
    assert.deepEqual(await a.resume(), guest);
    const request = a.last();
    const session = identity.authenticatePersonal(request)!;
    assert.equal(session.principal, guest.principal);
    assert.equal(identity.authenticate(request), null);
    assert.throws(() =>
      identity.proveJoin(
        new Request(request, { method: "POST" }),
        "team",
        "nonce",
      )
    );
    const foreign = new Request(request);
    foreign.headers.set("origin", "https://other.test");
    assert.equal(identity.authenticatePersonal(foreign), null);
    const send = (r: Request, path: string, body: unknown) =>
      identity.handle(
        new Request(origin + "/identity/" + path, {
          method: "POST",
          headers: {
            ...Object.fromEntries(r.headers),
            origin,
            "content-type": "application/json",
          },
          body: JSON.stringify(body),
        }),
      );
    const wrong = new Request(request);
    wrong.headers.set(
      "x-session-binding",
      b.last().headers.get("x-session-binding")!,
    );
    assert.equal(identity.authenticatePersonal(wrong), null);
    assert.equal((await send(request, "add/options", {})).status, 403);
    assert.equal((await send(request, "claim/options", {})).status, 403);
    const code = issue(dataDir);
    // Hold the signed requests so two valid ceremonies can arrive together.
    await a.page.evaluate(
      `window.claims=[];window.realFetch=fetch;window.fetch=async req=>{
   if(req.url.endsWith("claim/verify")){
     claims.push(await req.json());return new Response(null,{status:403});
   }
   return realFetch(req);
  }`,
    );
    for (let i = 0; i < 3; i++) {
      await assert.rejects(a.page.evaluate(`api.claim("${code}")`));
    }
    const [bad, one, two] = await a.page.evaluate<Record<string, unknown>[]>(
      "claims",
    );
    const verify = (body: unknown) => send(request, "claim/verify", body);
    assert.equal((await send(b.last(), "claim/verify", bad)).status, 403);
    assert.equal(
      (await verify({ ...one, assertion: bad.assertion })).status,
      403,
    );
    await assert.rejects(a.page.evaluate(`api.claim("${code}")`));
    const three = await a.page.evaluate("claims[3]");
    const results = await Promise.all([verify(two), verify(three)]);
    assert.deepEqual(results.map((r) => r.status).sort(), [200, 403]);
    const winner = await results.find((r) => r.ok)!.json();
    assert.equal(winner.principal, guest.principal);
    assert.equal(session.signal.aborted, true);
    assert.equal(identity.authenticatePersonal(request), null);
    assert.equal((await verify(two)).status, 403);
    assert.equal((await send(b.last(), "claim/options", { code })).status, 403);
    const keys =
      (await a.client.send("WebAuthn.getCredentials", a.auth)).credentials;
    const key = keys.find((k) =>
      Buffer.from(k.credentialId, "base64").toString("base64url") ===
        winner.credentialId
    )!;
    assert(key?.userHandle);
    identity.close();
    identity = open();
    const clean = await fresh();
    await clean.client.send("WebAuthn.addCredential", {
      ...clean.auth,
      credential: key,
    });
    assert.notEqual((await clean.resume()).principal, guest.principal);
    // A genuine signature with a substituted handle must not route by ID alone.
    await clean.page.evaluate(
      `window.original=fetch;window.fetch=async request=>{
      if(request.url.endsWith("/login/verify")){
        const body=await request.clone().json();
        body.response.response.userHandle="wrong";
        return original(new Request(request,{body:JSON.stringify(body)}));
      }
      return original(request);
    }`,
    );
    await assert.rejects(clean.page.evaluate("api.signIn()"));
    await clean.page.evaluate("window.fetch=original;true");
    const restored = await clean.page.evaluate<User>("api.signIn()");
    assert.equal(restored.principal, guest.principal);
    assert.equal(restored.provisional, false);
    const login = clean.last();
    assert.equal((await identity.handle(login.clone())).status, 403);
    await clean.page.reload();
    assert.deepEqual(await clean.resume(), restored);
    assert.equal(
      identity.authenticate(clean.last())?.principal,
      guest.principal,
    );
    await clean.page.evaluate("api.logout()");
    const next = await clean.resume();
    const claimed = await clean.page.evaluate<User>(
      `api.claim("${issue(dataDir)}")`,
    );
    assert.equal(claimed.principal, next.principal);
    await clean.page.reload();
    assert.deepEqual(await clean.resume(), claimed);
    // A legacy enrollment remains discoverable with the opt-in host enabled.
    identity.close();
    identity = open(false);
    const classic = await fresh();
    await assert.rejects(classic.resume());
    const existing = await classic.page.evaluate<User>(`(async()=>{
      const post=async(path,body)=> (await api.authorizedFetch("identity/create/"+path,{
        method:"POST",headers:{"content-type":"application/json"},body:JSON.stringify(body)
      })).json();
      const {ticket,options}=await post("options",{code:"${issue(dataDir)}"});
      const key=await navigator.credentials.create({publicKey:PublicKeyCredential.parseCreationOptionsFromJSON(options)});
      return post("verify",{ticket,response:key.toJSON()});
    })()`);
    assert(existing.principal);
    assert.deepEqual(
      (await classic.page.evaluate<User>("api.signIn()")).principal,
      existing.principal,
    );
    identity.close();
    identity = open();
    assert((await classic.resume()).provisional);
    assert.equal(
      (await classic.page.evaluate<User>("api.signIn()")).principal,
      existing.principal,
    );
    assert.deepEqual(
      (await classic.page.context().cookies()).map((c) => c.name).sort(),
      ["__Host-first", "__Host-personal"],
    );
  } finally {
    await browser.close();
    identity.close();
    Deno.removeSync(dataDir, { recursive: true });
    if (env === undefined) Deno.env.delete("GRAPH_LAB_ORIGIN");
    else Deno.env.set("GRAPH_LAB_ORIGIN", env);
  }
});
