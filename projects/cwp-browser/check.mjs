import { chromium } from "npm:playwright-core@1.60.0";
import assert from "node:assert/strict";
const files = new URL("../../tmp/cwp-browser/", import.meta.url);
const streams = new Map(), actions = [], releases = [], identity = [];
const controllers = Deno.args[0];
let auth, dir;
let done;
const delayed = new Promise((resolve) => done = resolve);
function send(controller, address, version = 1, projection) {
  const tree = ["bfds/Page", null, [
    ["bfds/Heading", null, [address]],
    ["bfds/Badge", {}, ["Ready"]],
    ["bfds/Card", {}, [["bfds/Text", null, ["<script>literal</script>"]]]],
    ["bfds/TextArea", [["field", "body"], ["autoFocus", true], [
      "label",
      "Description",
    ], ["onSubmit", "save"]], null],
    [
      "bfds/Button",
      { field: "body", onClick: "save", pendingLabel: "Saving" },
      ["Save"],
    ],
    ["bfds/Disclosure", { key: "more", onClick: "expand", label: "More" }, [[
      "bfds/Text",
      {},
      ["Visible"],
    ]]],
    ["bfds/Button", { address: "cwp://detail" }, ["Details"]],
    ["bfds/Button", { capability: "passkey.create" }, ["Register"]],
    ["bfds/Button", { capability: "passkey.get" }, ["Login"]],
  ]];
  controller.enqueue(
    new TextEncoder().encode(
      "data: " +
        JSON.stringify({ tree: projection ?? tree, title: "Test", version }) +
        "\r\n\r\n",
    ),
  );
}
const server = Deno.serve(
  { hostname: "127.0.0.1", port: 0, onListen() {} },
  async (req) => {
    const url = new URL(req.url);
    const path = url.pathname.slice("/first/".length);
    if (!url.pathname.startsWith("/first/")) {
      return new Response(null, {
        status: 404,
      });
    }
    if (!path || ["client.js", "style.css"].includes(path)) {
      return new Response(
        await Deno.readFile(new URL(path || "index.html", files)),
        {
          headers: {
            "Content-Type": !path
              ? "text/html"
              : path.endsWith(".js")
              ? "text/javascript"
              : "text/css",
          },
        },
      );
    }
    if (path.startsWith("identity/") && auth) {
      return auth.handle(new Request(url.origin + "/" + path, req));
    }
    if (path === "browser.js") {
      if (auth) {
        return new Response(await Deno.readFile(controllers + "/browser.js"), {
          headers: { "Content-Type": "text/javascript" },
        });
      }
      return new Response(
        `
 export const authorizedFetch=(url,init)=>fetch(url,{...init,headers:{...init?.headers,"x-test":"bound"}});
 export const resume=()=>authorizedFetch("resume"),claim=()=>authorizedFetch("claim"),signIn=()=>authorizedFetch("login")
 `,
        { headers: { "Content-Type": "text/javascript" } },
      );
    }
    if (auth) {
      const session = auth.authenticatePersonal(req);
      if (!session) return new Response(null, { status: 403 });
      if (path === "entrypoint") {
        identity.push([session.principal, session.provisional]);
      }
    } else assert.equal(req.headers.get("x-test"), "bound");
    if (path === "entrypoint") {
      return Response.json({
        entry: "session",
        address: "cwp://root",
        title: "Test",
      });
    }
    if (path === "events") {
      const { mount, address } = Object.fromEntries(url.searchParams);
      return new Response(
        new ReadableStream({
          start(controller) {
            streams.set(mount, controller);
            send(controller, address);
          },
        }),
        { headers: { "Content-Type": "text/event-stream" } },
      );
    }
    if (path === "invoke") {
      actions.push(await req.json());
      await delayed;
    } else if (path === "release") releases.push(await req.json());
    else identity.push(path);
    return Response.json({});
  },
);
let browser;
try {
  const origin = "http://localhost:" + server.addr.port;
  if (controllers) {
    const { createIdentity } = await import(controllers + "/mod.ts");
    dir = await Deno.makeTempDir();
    auth = createIdentity({ dataDir: dir, origin, provisional: true });
  }
  browser = await chromium.launch({
    executablePath: Deno.env.get("CHROME") ||
      "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
  });
  const page = await browser.newPage({
    viewport: { width: 375, height: 740 },
    isMobile: true,
    hasTouch: true,
  });
  page.setDefaultTimeout(4000);
  page.on("pageerror", console.error);
  await page.goto(origin + "/first/");
  const field = page.getByRole("textbox");
  await field.waitFor();
  assert(await field.evaluate((e) => e === document.activeElement));
  assert.equal(await page.locator(".bfds-card").count(), 1);
  assert(
    await page.evaluate(() =>
      document.documentElement.scrollWidth <= innerWidth
    ),
  );
  await field.fill("first");
  await field.press("Shift+Enter");
  await field.press("Enter");
  await page.getByText("Saving").waitFor();
  await field.fill("new edit");
  assert.equal(actions[0].value, "first\n");
  send(streams.get(actions[0].mount), "cwp://root", 2);
  await field.press("Enter");
  done();
  await page.getByText("Save", { exact: true }).waitFor();
  assert.equal(actions.length, 1);
  assert.equal(await field.inputValue(), "new edit");
  await page.getByText("More").click();
  await page.getByText("Visible").waitFor();
  await page.getByText("Details").click();
  await page.getByText("cwp://detail").waitFor();
  assert.equal(await field.inputValue(), "");
  await page.goBack();
  await page.getByText("cwp://root").waitFor();
  assert.equal(await field.inputValue(), "new edit");
  await page.getByText("Visible").waitFor();
  await page.getByText("More").click();
  await page.getByText("Visible").waitFor({ state: "hidden" });
  await page.goForward();
  await page.getByText("cwp://detail").waitFor();
  assert.equal(streams.size, 4);
  assert.equal(releases.length, 3);
  assert.deepEqual(actions.slice(1).map((a) => a.value), [
    "open",
    "open",
    "closed",
  ]);
  let credential, originalStream;
  for (const label of ["Register", "Login"]) {
    const target = label === "Register" ? page : await browser.newPage();
    let readKeys;
    target.setDefaultTimeout(6000);
    if (target !== page) originalStream = [...streams.values()].at(-1);
    if (auth) {
      const session = await target.context().newCDPSession(target);
      await session.send("WebAuthn.enable");
      const { authenticatorId } = await session.send(
        "WebAuthn.addVirtualAuthenticator",
        {
          options: {
            protocol: "ctap2",
            transport: "internal",
            hasResidentKey: true,
            hasUserVerification: true,
            isUserVerified: true,
            automaticPresenceSimulation: true,
          },
        },
      );
      if (credential) {
        await session.send("WebAuthn.addCredential", {
          authenticatorId,
          credential,
        });
      }
      readKeys = () =>
        session.send("WebAuthn.getCredentials", { authenticatorId });
    }
    if (target !== page) await target.goto(origin + "/first/");
    await Promise.all([
      target.waitForEvent("load"),
      target.getByText(label).click(),
    ]);
    await target.getByRole("textbox").waitFor();
    if (auth) {
      [credential] = (await readKeys()).credentials;
      assert(credential);
    }
  }
  if (auth) {
    const [[principal]] = identity;
    assert.notEqual(principal, identity[2][0]);
    assert.deepEqual(identity, [[principal, true], [principal, false], [
      identity[2][0],
      true,
    ], [principal, false]]);
    console.log(
      "PASS real provisional session, virtual WebAuthn claim and fresh-context sign-in",
    );
  } else {
    assert.deepEqual(identity, [
      "resume",
      "claim",
      "resume",
      "resume",
      "login",
      "resume",
    ]);
  }
  const edit = (revision, value) =>
    send(originalStream, "cwp://root", revision, ["bfds/Page", {}, [
      ["bfds/Input", {
        field: "label",
        label: "Label",
        value,
        revision,
        onSubmit: "update",
      }, []],
    ]]);
  edit(4, "before");
  const input = page.getByLabel("Label");
  await input.fill("mine");
  edit(5, "newer");
  await page.getByText(/Current value/).waitFor();
  await input.press("Enter");
  await page.getByText(/Review the latest/).waitFor();
  assert(!actions.some((a) => a.id === "update"));
  await page.getByText("Use current value").click();
  assert.equal(await input.inputValue(), "newer");
  if (Deno.args[1]) {
    const tree = JSON.parse(await Deno.readTextFile(Deno.args[1]));
    send(originalStream, "cwp://root", 6, tree);
    await page.getByRole("heading").first().waitFor();

    await field.waitFor();
    assert(
      await page.evaluate(() =>
        document.documentElement.scrollWidth <= innerWidth
      ),
    );
    if (Deno.args[3] === "--workloop") {
      await page.getByRole("heading", { name: "Workloop", exact: true }).waitFor();
      const sendButton = page.getByRole("button", { name: "Send", exact: true });
      await sendButton.waitFor();
      assert(await sendButton.evaluate((el) => el.classList.contains("bfds-button")));
    }
    if (Deno.args[2]) {
      await page.screenshot({ path: Deno.args[2], fullPage: true });
    }
    console.log("PASS supplied pack tree");
  }
  originalStream.close();
  await page.getByText("Try again").waitFor();
  assert.equal(await field.count(), 0);
  console.log(
    "PASS BFDS, 375px, keyboard, pending edit, Back/Forward, release, identity adapter calls",
  );
} finally {
  done();
  await browser?.close();
  await server.shutdown();
  auth?.close();
  if (dir) await Deno.remove(dir, { recursive: true });
}
