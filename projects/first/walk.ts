/// <reference lib="dom" />
import { chromium } from "npm:playwright@1.60.0";
import assert from "node:assert/strict";
import { origin } from "../graph-lab/browser.ts";
const [target, widthArg, out] = Deno.args;
const live = target === "lab", width = Number(widthArg);
const url = (live ? origin : "http://localhost:45131") + "/first/";
const code = live
  ? (await new Response(Deno.stdin.readable).text()).trim()
  : "";
if (live && !/^[\w-]{43}$/.test(code)) {
  throw Error("Require a fresh synthetic enrollment");
}
const browser = await chromium.launch();
const q = "I’m showing Acme our product on Friday. What should I prepare?";
const objective =
  "Remember this objective for me. Have a five-minute Acme demo ready by Friday.";
const fresh = async () => {
  const context = await browser.newContext({
    viewport: { width, height: 850 },
    serviceWorkers: "block",
  });
  const page = await context.newPage();
  page.setDefaultTimeout(120000);
  page.on("response", (r) => {
    if (
      r.url().includes("/claim/") || r.status() >= 400 && r.status() !== 401
    ) {
      console.info("response", new URL(r.url()).pathname, r.status());
    }
  });
  page.on(
    "pageerror",
    (e) => console.log("Page error", e.message.slice(0, 100)),
  );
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
  const start = Date.now();
  await page.goto(url);
  await page.locator("textarea").waitFor();
  console.log(width, "composer ms", Date.now() - start);
  const me = () =>
    page.evaluate(async () => {
      const response = await fetch("identity/me", {
        headers: {
          "x-session-binding": sessionStorage.getItem("cwp.first.binding")!,
        },
      });
      return (await response.json()).principal;
    });
  const shot = async (name: string) => {
    const overflow = await page.evaluate(() =>
      document.documentElement.scrollWidth - innerWidth
    );
    console.log(name, "overflow px", overflow);
    if (out) {
      await page.screenshot({
        path: out + "/" + width + "-" + name + ".png",
        fullPage: true,
      });
    }
    assert(overflow <= 1);
  };
  return { context, page, auth, client, me, shot };
};
try {
  const a = await fresh();
  const { page } = a;
  const principal = await a.me();
  assert(principal);
  await a.shot("guest");
  const send = async (text: string) => {
    const start = Date.now();
    await page.locator("textarea").fill(text);
    await page.locator("textarea").press("Enter");
    await page.getByText(text, { exact: true }).and(
      page.locator("main :not(textarea)"),
    ).waitFor();
    console.log("commit visible ms", Date.now() - start);
    return start;
  };
  const start = await send(q);
  await page.getByText("Your coworker", { exact: true }).first().waitFor();
  console.log("first reply ms", Date.now() - start);
  const reply = (await page.locator("main").innerText()).split("Your coworker")
    .at(-1)!;
  console.log(reply.slice(0, 450));
  assert(
    /Acme/i.test(reply) && /demo|practice|rehears|walkthrough/i.test(reply),
  );
  await send(objective);
  await page.getByText("Due Friday", { exact: true }).waitFor();
  await a.shot("friday");
  await page.getByText("View objective", { exact: true }).click();
  const input = page.locator("input");
  assert.equal(await input.inputValue(), "Friday");
  await input.fill("Thursday");
  const response = page.waitForResponse((r) => r.url() === url + "invoke");
  await page.getByText("Save deadline", { exact: true }).click();
  assert((await response).ok());
  await page.getByText("Save deadline", { exact: true }).waitFor();
  assert.equal(await input.inputValue(), "Thursday");
  await a.shot("detail");
  await page.getByText("Back to conversation", { exact: true }).click();
  await page.getByText("Due Thursday", { exact: true }).waitFor();
  await a.shot("thursday");
  const b = await fresh();
  assert.notEqual(await b.me(), principal);
  assert.equal(await b.page.getByText(q, { exact: true }).count(), 0);
  await b.context.close();
  if (live) {
    page.once("dialog", async (d) => {
      assert.equal(d.type(), "prompt");
      await d.accept(code);
    });
  }
  await page.getByText("Save with a passkey", { exact: true }).click();
  await page.getByText("Sign in", { exact: true }).waitFor({
    state: "detached",
  });
  await page.getByText("Due Thursday", { exact: true }).waitFor();
  assert.equal(await a.me(), principal);
  const { credentials } = await a.client.send(
    "WebAuthn.getCredentials",
    a.auth,
  );
  assert.equal(credentials.length, 1);
  await a.context.close();
  const c = await fresh();
  await c.client.send("WebAuthn.addCredential", {
    ...c.auth,
    credential: credentials[0],
  });
  const restore = Date.now();
  await c.page.getByText("Sign in", { exact: true }).click();
  await c.page.getByText("Due Thursday", { exact: true }).waitFor();
  console.log("resume ms", Date.now() - restore);
  assert.equal(await c.me(), principal);
  for (const text of [q, objective]) {
    assert.equal(await c.page.getByText(text, { exact: true }).count(), 1);
  }
  const follow = "Give me a short tip for staying calm before a presentation.";
  await c.page.locator("textarea").fill(follow);
  await c.page.locator("textarea").press("Enter");
  await c.page.getByText(follow, { exact: true }).waitFor();
  await c.page.getByText("Your coworker", { exact: true }).nth(2).waitFor();
  await c.page.reload();
  await c.page.getByText(follow, { exact: true }).waitFor();
  await c.page.getByText("Due Thursday", { exact: true }).waitFor();
  assert.equal(
    await c.page.getByText("Your coworker", { exact: true }).count(),
    3,
  );
  await c.shot("resumed");
  console.log("PASS claim, isolation, fresh context, free-form follow-up");
} finally {
  await browser.close();
}
