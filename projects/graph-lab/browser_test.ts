import { origin, run } from "./browser.ts";
import assert from "node:assert/strict";

// No server. Chromium performs both WebAuthn ceremonies on intercepted pages.
Deno.test("isolated resident keys across browser processes", async () => {
  const root = await Deno.makeTempDir();
  const ids = new Map<string, string>();
  let mismatch = false;
  try {
    const visit = async (id: string, first = false) => {
      await run(
        [
          "browser",
          "--identity",
          id,
          ...(first ? ["--enroll-stdin"] : []),
          "--headless",
          "--require-team",
          "--screenshot",
          "--diagnostics",
        ],
        root,
        async (context) => {
          await context.route("**/*", async (route) => {
            const url = route.request().url();
            if (url === origin + "/personal/ensure") {
              const key = route.request().postData()!;
              if (!ids.has(key)) ids.set(key, "graph-" + ids.size);
              return route.fulfill({
                json: {
                  graphRef: mismatch ? "changed" : ids.get(key),
                  memberships: ["synthetic"],
                },
              });
            }
            if (url !== origin + "/") return route.abort();
            await route.fulfill({
              contentType: "text/html",
              body: `
            <button onclick="login(true)">Create an account</button>
            <button onclick="login(false)">Sign in with a passkey</button>
            <input aria-label="Message">
            <script>
            async function login(create){
              console.error("secret-fixture-marker");
              if(create && prompt("One-time enrollment code")!=="x".repeat(43))return;
              const challenge=crypto.getRandomValues(new Uint8Array(32));
              const key=create?await navigator.credentials.create({publicKey:{
                challenge,rp:{name:"Lab"},user:{id:new Uint8Array([1]),name:"test",displayName:"test"},
                pubKeyCredParams:[{type:"public-key",alg:-7}],
                authenticatorSelection:{residentKey:"required",userVerification:"required"}
              }}):await navigator.credentials.get({publicKey:{challenge,userVerification:"required"}});
              await fetch("/personal/ensure",{method:"POST",body:key.id});
            }
            </script>`,
            });
          });
        },
        new Response("x".repeat(43)).body!,
      );
    };
    await visit("alice", true);
    await visit("bob", true);
    assert.equal(ids.size, 2);
    await visit("alice");
    await visit("bob");
    assert.equal(ids.size, 2);
    for (const id of ["alice", "bob"]) {
      const dir = root + "/" + id;
      assert.equal(Deno.statSync(dir).mode! & 0o777, 0o700);
      for (const entry of Deno.readDirSync(dir)) {
        assert.equal(
          Deno.statSync(dir + "/" + entry.name).mode! & 0o777,
          0o600,
        );
      }
    }
    mismatch = true;
    await assert.rejects(visit("alice"));
  } finally {
    await Deno.remove(root, { recursive: true });
  }
});
