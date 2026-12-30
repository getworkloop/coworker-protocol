import {
  type BrowserContext,
  type CDPSession,
  chromium,
} from "npm:playwright@1.60.0";

export const origin = "https://graph-34-41-225-201.sslip.io";
const usage =
  "workloop-lab browser --identity alice|bob [--headless] [--enroll-stdin] [--require-team] [--screenshot] [--diagnostics]";
type Credential = Awaited<ReturnType<typeof credentials>>[number];
async function credentials(client: CDPSession, authenticatorId: string) {
  return (await client.send("WebAuthn.getCredentials", { authenticatorId }))
    .credentials;
}
type State = { credential: Credential; graph?: string };
function privateDirectory(path: string) {
  try {
    Deno.mkdirSync(path, { mode: 0o700 });
  } catch (e) {
    if (!(e instanceof Deno.errors.AlreadyExists)) throw e;
  }
  const info = Deno.lstatSync(path);
  if (
    !info.isDirectory || info.uid !== Deno.uid() ||
    (info.mode! & 0o777) !== 0o700
  ) throw Error();
}
function read(path: string): State | undefined {
  try {
    const info = Deno.lstatSync(path);
    if (
      !info.isFile || info.uid !== Deno.uid() || (info.mode! & 0o777) !== 0o600
    ) throw Error();
    const state = JSON.parse(Deno.readTextFileSync(path));
    if (
      state.credential.rpId !== new URL(origin).hostname ||
      !state.credential.isResidentCredential
    ) throw Error();
    return state;
  } catch (e) {
    if (!(e instanceof Deno.errors.NotFound)) throw e;
  }
}
function save(path: string, state: State) {
  const temp = path + "." + crypto.randomUUID();
  Deno.writeTextFileSync(temp, JSON.stringify(state), {
    createNew: true,
    mode: 0o600,
  });
  Deno.renameSync(temp, path);
}
function promptCode() {
  if (!Deno.stdin.isTerminal()) throw Error();
  console.log(
    "Enter synthetic lab enrollment code (hidden), then press Return.",
  );
  const byte = new Uint8Array(1);
  let value = "";
  Deno.stdin.setRaw(true);
  try {
    while (Deno.stdin.readSync(byte)) {
      if (byte[0] === 13 || byte[0] === 10) return value;
      if (byte[0] === 3 || byte[0] === 4) break;
      if (byte[0] === 127 || byte[0] === 8) value = value.slice(0, -1);
      else value += String.fromCharCode(byte[0]);
    }
    throw Error();
  } finally {
    Deno.stdin.setRaw(false);
  }
}
export async function run(
  args: string[],
  root: string,
  fixture?: (context: BrowserContext) => Promise<void>,
  input?: ReadableStream<Uint8Array>,
) {
  const [command, flag, id, ...flags] = args;
  if (
    command !== "browser" || flag !== "--identity" ||
    (id !== "alice" && id !== "bob") ||
    flags.some((f) =>
      ![
        "--headless",
        "--enroll-stdin",
        "--require-team",
        "--screenshot",
        "--diagnostics",
      ].includes(f)
    )
  ) throw Error();
  const headless = flags.includes("--headless");
  const dir = root + "/" + id;
  privateDirectory(root);
  privateDirectory(dir);
  using lock = Deno.openSync(dir + "/lock", {
    write: true,
    create: true,
    mode: 0o600,
  });
  if (!lock.tryLockSync(true)) throw Error();
  const path = dir + "/state.json";
  let state = read(path);
  let code = "";
  if (flags.includes("--enroll-stdin")) {
    if (state || (!input && Deno.stdin.isTerminal())) throw Error();
    code = (await new Response(input ?? Deno.stdin.readable).text()).trim();
  } else if (headless && !state) {
    console.error("First launch needs synthetic enrollment.");
    throw Error();
  }
  if (!state) {
    if (!flags.includes("--enroll-stdin")) code = promptCode();
    if (!/^[A-Za-z0-9_-]{43}$/.test(code)) throw Error();
  }
  const browser = await chromium.launch({
    headless,
    chromiumSandbox: true,
    args: [
      "--host-resolver-rules=MAP * ~NOTFOUND, EXCLUDE " +
      new URL(origin).hostname,
    ],
    env: { HOME: Deno.env.get("HOME")!, PATH: Deno.env.get("PATH")! },
  });
  try {
    const context = await browser.newContext({
      serviceWorkers: "block",
      acceptDownloads: false,
    });
    if (fixture) await fixture(context);
    await context.route(
      "**/*",
      (route) =>
        new URL(route.request().url()).origin === origin
          ? route.fallback()
          : route.abort(),
    );
    await context.routeWebSocket("**/*", (ws) => ws.close());
    const page = await context.newPage();
    context.on("page", (other) => {
      if (other !== page) void other.close().catch(() => {});
    });
    page.setDefaultTimeout(180000);
    if (flags.includes("--diagnostics")) {
      page.on(
        "console",
        (msg) =>
          console.log(
            "console",
            ["error", "warning", "info"].includes(msg.type())
              ? msg.type()
              : "other",
          ),
      );
      page.on("pageerror", () => console.log("page error"));
      page.on(
        "requestfinished",
        (req) =>
          console.log(
            "network",
            req.existingResponse()?.status(),
            Math.round(req.timing().responseEnd),
            "ms",
          ),
      );
      page.on("requestfailed", () => console.log("network failed"));
    }
    const client = await context.newCDPSession(page);
    await client.send("WebAuthn.enable");
    const token = await client.send("WebAuthn.addVirtualAuthenticator", {
      options: {
        protocol: "ctap2",
        transport: "internal",
        hasResidentKey: true,
        hasUserVerification: true,
        isUserVerified: true,
        automaticPresenceSimulation: true,
      },
    });
    if (state) {
      await client.send("WebAuthn.addCredential", {
        ...token,
        credential: state.credential,
      });
    }
    // Persist immediately, including when a user closes the tab during registration.
    let failed = false;
    const persist = (credential: Credential) => {
      if (
        credential.rpId !== new URL(origin).hostname ||
        !credential.isResidentCredential ||
        (state && state.credential.credentialId !== credential.credentialId)
      ) throw Error();
      state = { ...state, credential };
      save(path, state);
    };
    for (
      const event of [
        "WebAuthn.credentialAdded",
        "WebAuthn.credentialAsserted",
      ] as const
    ) {
      client.on(event, ({ credential }) => {
        try {
          persist(credential);
        } catch {
          failed = true;
          void browser.close().catch(() => {});
        }
      });
    }
    if (code) {
      page.once("dialog", async (dialog) => {
        try {
          if (
            dialog.type() === "prompt" &&
            dialog.message() === "One-time enrollment code" &&
            new URL(page.url()).origin === origin
          ) {
            await dialog.accept(code);
          } else await dialog.dismiss();
        } catch {
          failed = true;
        } finally {
          code = "";
        }
      });
    }
    const ready = page.waitForResponse(
      (r) => r.url() === origin + "/personal/ensure",
      { timeout: 180000 },
    );
    void ready.catch(() => {});
    await page.goto(origin, { waitUntil: "domcontentloaded" });
    if (new URL(page.url()).origin !== origin) throw Error();
    await page.getByRole("button", {
      exact: true,
      name: state ? "Sign in with a passkey" : "Create an account",
    }).click();

    const response = await ready;
    if (!response.ok()) throw Error();
    const { graphRef, memberships } = await response.json();
    const keys = await credentials(client, token.authenticatorId);
    if (
      keys.length !== 1 || typeof graphRef !== "string" || !graphRef || failed
    ) throw Error();
    persist(keys[0]);
    if (state!.graph !== undefined && state!.graph !== graphRef) throw Error();
    const other = read(
      root + "/" + (id === "alice" ? "bob" : "alice") + "/state.json",
    );
    if (
      other?.graph === graphRef ||
      other?.credential.credentialId === keys[0].credentialId
    ) throw Error();
    const returning = !!state!.graph;
    state!.graph = graphRef;
    save(path, state!);
    if (
      flags.includes("--require-team") &&
      (!Array.isArray(memberships) || !memberships.length)
    ) {
      console.error("No team membership confirmed.");
      throw Error();
    }
    console.log(
      id,
      returning ? "graph matched" : "graph recorded",
      Array.isArray(memberships) ? memberships.length : "unknown",
      "teams",
    );
    if (flags.includes("--screenshot")) {
      await page.getByLabel("Message", { exact: true }).waitFor();
      const bytes = await page.screenshot({
        style:
          "* { color: transparent !important; text-shadow:none !important; -webkit-text-fill-color:transparent !important } input,textarea,canvas,img,iframe { visibility:hidden !important }",
      });
      Deno.writeFileSync(dir + "/" + Date.now() + ".png", bytes, {
        createNew: true,
        mode: 0o600,
      });
    }
    if (!headless && !page.isClosed()) {
      await new Promise((resolve) => page.once("close", resolve));
    }
    if (failed) throw Error();
  } finally {
    await browser.close();
  }
}
if (import.meta.main) {
  if (Deno.args[0] === "--help") console.log(usage);
  else {try {
      const home = Deno.env.get("HOME");
      if (!home?.startsWith("/")) throw Error();
      await run(Deno.args, home + "/.workloop-lab");
    } catch {
      console.error(
        "Lab session failed. Check identity lock, private state, enrollment and lab availability.\n" +
          usage,
      );
      Deno.exitCode = 1;
    }}
}
