// Run with a dedicated simulator and a disposable host from the main branch of CWR.
import { TextLineStream } from "jsr:@std/streams@1/text-line-stream";
import { pathToFileURL as toFileUrl } from "node:url";

const [device, app, hostRoot, mode] = Deno.args;
if (
  !device || !app || !hostRoot || !["full", "delta", "fallback"].includes(mode)
) {
  throw Error(
    "Expected simulator, .app, absolute CWR root, full, delta or fallback",
  );
}
const root = hostRoot + "/projects/teamworkloop";
const { connectRoom } = await import(toFileUrl(root + "/remote.ts").href);
const bundle = "com.getworkloop.teamworkloop.smoke";
const dir = Deno.makeTempDirSync();
const folder = dir + "/room";
const host = new Deno.Command(Deno.execPath(), {
  args: [
    "run",
    "-A",
    root + "/io.ts",
    "chat",
    "host",
    folder,
    "--port",
    "0",
    "--assistant",
    ...(mode === "fallback" ? ["--no-resume-prototype"] : []),
  ],
  env: { TEAMWORKLOOP_CODEX_HOME: dir },
  stdout: "piped",
}).spawn();
async function sim(...args: string[]) {
  const r = await new Deno.Command("xcrun", {
    args: ["simctl", ...args],
    stderr: "inherit",
  }).output();
  if (!r.success) throw Error("simctl " + args[0]);
  return new TextDecoder().decode(r.stdout).trim();
}
let installed = false;
try {
  const lines = host.stdout.pipeThrough(new TextDecoderStream()).pipeThrough(
    new TextLineStream(),
  ).getReader();
  const port = Number((await lines.read()).value?.split(" ").at(-1));
  const peer = await connectRoom(folder + "/dan.invite", "127.0.0.1", port);
  const thread = await peer.createConversation(
    mode,
    peer.conversations[0].ref[2],
  );
  for (let i = 0; i < 20; i++) {
    await thread.sendMessage(
      "History " + i +
        " — A message in a longer thread to check your reading position.",
    );
  }
  console.log(mode, "seeded");
  await sim("install", device, app);
  installed = true;
  const docs = await sim("get_app_container", device, bundle, "data") +
    "/Documents/";
  const ticket = JSON.parse(
    await Deno.readTextFile(folder + "/randall.invite"),
  );
  await Deno.writeTextFile(
    docs + "fixture.invite",
    JSON.stringify({
      ...ticket,
      host: "127.0.0.1",
      port,
      ...(mode === "full" ? { resumeV1: false } : {}),
    }),
    { mode: 0o600 },
  );
  Deno.env.set("SIMCTL_CHILD_TEST_PORT", String(port));
  Deno.env.set("SIMCTL_CHILD_TEST_REPLAY", mode);
  const hold = Deno.args.includes("--hold");
  if (hold) Deno.env.set("SIMCTL_CHILD_TEST_HOLD", "1");
  await sim("launch", device, bundle);
  const wait = async (file: string) => {
    for (let i = 0; i < 900; i++) {
      if (await Deno.stat(docs + "failure").catch(() => false)) {
        throw Error(await Deno.readTextFile(docs + "failure"));
      }
      if (await Deno.stat(docs + file).catch(() => false)) return;
      await new Promise((r) => setTimeout(r, 100));
    }
    throw Error("Timeout waiting for " + file);
  };
  await wait("offline");
  console.log(mode, "offline");
  await thread.sendMessage("one");
  await thread.sendMessage("two");
  if (hold) await Deno.writeTextFile(docs + "go", "");
  await wait("receipt");
  console.log(
    mode,
    await Deno.readTextFile(docs + "timing"),
    "draft sent and acknowledged",
  );
  await peer.close();
} finally {
  try {
    host.kill();
  } catch { /* stopped */ }
  await host.status;
  if (installed) await sim("uninstall", device, bundle);
  await Deno.remove(dir, { recursive: true });
}
