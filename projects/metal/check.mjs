import assert from "node:assert/strict";
import { mkdirSync, writeFileSync } from "node:fs";
import { createHash } from "node:crypto";
const cache = process.env.NPM_CACHE ??
  process.env.HOME + "/Library/Caches/deno/npm/registry.npmjs.org";
const { chromium } = await import(cache + "/playwright-core/1.60.0/index.mjs");
const browser = await chromium.launch();
const out = "projects/metal/evidence/";
mkdirSync(out, { recursive: true });
let hash;
const errors = [];
const url = (port) => "http://127.0.0.1:" + port;
async function open(port) {
  const p = await browser.newPage({ viewport: { width: 1024, height: 940 } });
  p.setDefaultTimeout(120000);
  p.on("pageerror", (e) => errors.push(String(e)));
  await p.goto(url(port));
  await p.locator("header").waitFor();
  const js = await (await p.request.get(url(port) + "/client.js")).body();
  const digest = createHash("sha256").update(js).digest("hex");
  hash ??= digest;
  assert.equal(digest, hash);
  return p;
}
const snap = (page, name) =>
  page.screenshot({ path: out + name + ".png", fullPage: true });
const forge = async (page, id, version = 1) =>
  (await page.request.post(url(new URL(page.url()).port) + "/invoke", {
    headers: { origin: new URL(page.url()).origin },
    data: { version, id, value: "forged" },
  })).status();
const toggle = (p, label) =>
  p.locator("summary:visible").filter({ hasText: label }).first().click();
async function scenario(port, label, status, expected, note) {
  const [a, b, scout] = await Promise.all([port, port + 1, port + 2].map(open));
  const log = { status, hash };
  const start = await b.locator("main").innerText();
  assert.match(start, /Inbox\s*5/);
  assert.equal(await b.locator("main > details").count(), 10);
  await toggle(scout, "Approve 15%");
  assert.equal(await scout.getByRole("button").count(), 0);
  if (status === "approved") {
    await snap(a, "01-inbox");
    log.denied = await forge(scout, "approve");
    assert.equal(log.denied, 403);
    assert.equal(await b.locator("main").innerText(), start);
  }
  await toggle(b, "Customer Success");
  await toggle(b, "Acme renewal");
  await b.getByText("blocked", { exact: false }).first().waitFor();
  await toggle(a, "Approve 15%");
  const input = a.getByRole("textbox");
  await input.fill(note);
  await toggle(a, "Review account health");
  await toggle(a, "Check product usage");
  await a.getByText(/100 to 58/).first().waitFor();
  if (status === "approved") await snap(a, "02-usage");
  await toggle(a, "Check product usage");
  await toggle(a, "Consult Maya Patel");
  await a.getByText(/cheaper vendor/).first().waitFor();
  await toggle(a, "Review account health");
  assert.equal(await input.inputValue(), note);
  const sent = a.waitForRequest("**/invoke");
  const done = a.waitForResponse("**/invoke");
  const t = Date.now();
  await a.getByRole("button", { name: label, exact: true }).click();
  await sent;
  log.concurrent = await forge(
    b,
    status === "approved" ? "decline" : "approve",
  );
  assert.equal(log.concurrent, 409);
  await b.locator("aside b").filter({ hasText: "4" }).waitFor();
  log.decisionMs = Date.now() - t;
  assert.equal((await done).status(), 204);
  await b.locator("main > p").filter({ hasText: expected }).waitFor();
  log.followUpMs = Date.now() - t;
  log.stale = await forge(b, "decline");
  assert.equal(log.stale, 409);
  async function verify(p) {
    assert.equal(await p.locator("aside b").innerText(), "4");
    assert.equal(await p.getByText(/Approve 15% off/).count(), 0);
    assert.equal(await p.getByRole("button").count(), 0);
    assert.equal(
      await p.locator("main > details > summary").filter({
        hasText: "0 pending",
      }).count(),
      1,
    );
    assert.equal(
      await p.locator("main > details > summary").filter({
        hasText: "1 pending",
      }).count(),
      4,
    );
    const history = p.locator("h2 + details").filter({
      has: p.locator("summary").filter({ hasText: status }),
    }).first();
    await history.waitFor();
    if (!await history.evaluate((el) => el.open)) {
      await history.locator(":scope > summary").click();
    }
    assert.match(await history.innerText(), expected);
    if (note) assert.ok((await history.innerText()).includes(note));
    assert.match(
      await p.locator("main > p").allInnerTexts().then((x) => x.join(" ")),
      new RegExp("Usman Gul · " + status),
    );
  }
  await verify(b);
  await verify(a);
  assert.match(
    await b.locator("details[open] details[open]").first().innerText(),
    /prepared/,
  );
  assert.match(
    await b.locator("details[open] details[open]").first().innerText(),
    expected,
  );
  if (status === "approved") await snap(b, "03-second-session");
  await b.reload();
  await b.locator("header").waitFor();
  await verify(b);
  if (status === "approved") {
    await b.setViewportSize({ width: 390, height: 820 });
  }
  await snap(b, status + "-reload");
  assert.ok(
    await b.evaluate(() => document.documentElement.scrollWidth <= innerWidth),
  );
  log.reloaded = await b.locator("main").innerText();
  console.log(status, log.decisionMs, log.followUpMs);
  writeFileSync(out + status + ".json", JSON.stringify(log, null, 2) + "\n");
}
async function tasks() {
  const p = await open(19288);
  await p.getByText("Build the release").waitFor();
  await snap(p, "tasks");
  await p.getByRole("combobox").click();
  await p.getByRole("option", { name: "sam" }).click();
  await p.getByRole("button", { name: "Assign", exact: true }).click();
  await p.getByText("assigned", { exact: true }).waitFor();
  await snap(p, "assigned");
  writeFileSync(
    out + "tasks.json",
    JSON.stringify(
      { hash, view: await p.locator("main").innerText() },
      null,
      2,
    ) + "\n",
  );
}
const tests = {
  approved: () =>
    scenario(
      19276,
      "Approve",
      "approved",
      /Drafted a two-year offer at \$102,000\/year.*Acme has not accepted/,
      "Maya, review before sending.",
    ),
  declined: () =>
    scenario(19280, "Decline", "declined", /10% limit, \$108,000\/year/, ""),
  changes: () =>
    scenario(
      19284,
      "Request changes",
      "changes",
      /Returned to Scout and Maya Patel for revision/,
      "Compare a one-year option.",
    ),
  tasks,
};
try {
  const selected = process.argv.slice(2);
  const results = await Promise.allSettled(
    (selected.length ? selected : Object.keys(tests)).map((k) => tests[k]()),
  );
  for (const r of results) {
    if (r.status === "rejected") {
      console.error(r.reason);
      process.exitCode = 1;
    }
  }
  assert.deepEqual(errors, []);
} finally {
  await browser.close();
}
