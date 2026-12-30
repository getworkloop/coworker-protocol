import { chromium } from "playwright-core";
import { createServer } from "node:http";
import { readFileSync } from "node:fs";
import { spawn } from "node:child_process";
import { createInterface } from "node:readline";
import assert from "node:assert/strict";
import { once } from "node:events";

const origin = "http://localhost:53871";
const files = new Map([
  ["/", "<!doctype html><title>Synthetic Mesh test</title>"],
  ["/client.js", readFileSync("client.js")],
  ["/ethers.js", readFileSync("node_modules/ethers/dist/ethers.min.js")],
]);
const server = createServer((req, res) => {
  if (
    req.method !== "GET" || !files.has(req.url) ||
    !["localhost:53871", "127.0.0.1:53871"].includes(req.headers.host)
  ) {
    return res.writeHead(403).end();
  }
  res.writeHead(200, {
    "Content-Type": req.url === "/" ? "text/html" : "text/javascript",
    "Content-Security-Policy":
      "default-src 'none'; script-src 'self'; frame-ancestors 'none'",
  }).end(files.get(req.url));
});
server.listen(53871, "127.0.0.1");
await once(server, "listening");
let browser, proc;
try {
  browser = await chromium.launch({ executablePath: process.env.CHROME });
  console.log("Chromium", browser.version());
  const page = await browser.newPage();
  await page.route(
    "**/*",
    (route) =>
      [origin, "http://127.0.0.1:53871"].includes(
          new URL(route.request().url()).origin,
        )
        ? route.continue()
        : route.abort(),
  );
  const cdp = await page.context().newCDPSession(page);
  await cdp.send("WebAuthn.enable");
  const add = (hasPrf) =>
    cdp.send("WebAuthn.addVirtualAuthenticator", {
      options: {
        protocol: "ctap2",
        ctap2Version: "ctap2_1",
        transport: "internal",
        hasResidentKey: true,
        hasUserVerification: true,
        isUserVerified: true,
        automaticPresenceSimulation: true,
        hasPrf,
      },
    });
  const auth = await add(true);
  const call = (method, arg) =>
    page.evaluate(
      async ([name, value]) => (await import("./client.js"))[name](value),
      [method, arg],
    );
  await page.goto(origin);
  const address = await call("enroll");
  await page.reload();
  const record = await page.evaluate(() => {
    if (localStorage.length !== 1) throw Error("Extra storage");
    return JSON.parse(localStorage["mesh-v1"]);
  });
  assert.deepEqual(Object.keys(record).sort(), [
    "address",
    "box",
    "id",
    "iv",
    "salt",
  ]);
  assert.equal(record.address, address);
  assert.equal(record.box.length, 98);
  console.log("PASS PRF + UV enrollment and reload");
  proc = spawn("uv", [
    "run",
    "--offline",
    "--no-project",
    "--with",
    "eth-account==0.14.0",
    "--with",
    "pydantic==2.14.4",
    "python",
    "-I",
    "verifier.py",
  ], { stdio: ["pipe", "pipe", "inherit"] });
  const done = once(proc, "exit");
  const lines = createInterface({ input: proc.stdout })[Symbol.asyncIterator]();
  async function exchange(value) {
    proc.stdin.write(value + "\n");
    const line = await lines.next();
    assert(!line.done, "Verifier exited early");
    return line.value;
  }
  const cert = JSON.parse(await exchange(address));
  for (const chain of [[], [cert]]) {
    console.log(await exchange(await call("sign", chain)));
  }
  assert.equal((await done)[0], 0);

  async function reject(label, method, pattern) {
    await assert.rejects(call(method), pattern);
    console.log("PASS rejected", label);
  }
  const restore = (value) =>
    page.evaluate((v) => localStorage["mesh-v1"] = JSON.stringify(v), value);
  const id = await call("register");
  assert.notEqual(id, record.id);
  await restore({ ...record, id });
  await reject("other credential", "sign", /OperationError/);
  await restore({
    ...record,
    box: record.box.slice(0, -1) + (record.box.endsWith("0") ? "1" : "0"),
  });
  await reject("modified ciphertext", "sign", /OperationError/);
  await restore(record);
  await cdp.send("WebAuthn.setUserVerified", {
    ...auth,
    isUserVerified: false,
  });
  await reject(
    "failed UV",
    "sign",
    /NotAllowedError|Expected presence and verification/,
  );
  await cdp.send("WebAuthn.removeVirtualAuthenticator", auth);
  await add(false);
  await reject("no PRF", "register", /PRF unavailable/);
  const withoutPrf = await page.evaluate(async () => {
    const c = await navigator.credentials.create({
      publicKey: {
        challenge: crypto.getRandomValues(new Uint8Array(32)),
        rp: { name: "No PRF" },
        user: { id: new Uint8Array([1]), name: "test", displayName: "test" },
        pubKeyCredParams: [{ type: "public-key", alg: -7 }],
        authenticatorSelection: { userVerification: "required" },
      },
    });
    return "0x" + new Uint8Array(c.rawId).toHex();
  });
  await restore({ ...record, id: withoutPrf });
  await reject("missing assertion PRF", "sign", /Missing PRF output/);
  await page.goto("http://127.0.0.1:53871");
  await restore(record);
  for (const method of ["sign", "enroll"]) {
    await reject("alternate origin " + method, method, /Unauthorized origin/);
  }
} finally {
  proc?.kill();
  await browser?.close();
  server.close();
}
