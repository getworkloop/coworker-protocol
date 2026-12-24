// deno run -A test_simulator.ts <booted simulator UDID> <SIMULATOR_TEST app directory>
import { connectRoom } from "../remote.ts";
import { TextLineStream } from "jsr:@std/streams@1/text-line-stream";

const [device, app] = Deno.args;
if (!device || !app) throw Error("Expected simulator UDID and .app");
const bundle = "com.getworkloop.teamworkloop.smoke";
const dir = Deno.makeTempDirSync();
const folder = dir + "/room";
const host = new Deno.Command(Deno.execPath(), {
  args: [
    "run",
    "-A",
    import.meta.dirname + "/../io.ts",
    "chat",
    "host",
    folder,
    "--port",
    "0",
    "--assistant",
  ],
  env: { TEAMWORKLOOP_CODEX_HOME: dir },
  stdout: "piped",
}).spawn();
const sim = async (...args: string[]) => {
  const result = await new Deno.Command("xcrun", {
    args: ["simctl", ...args],
    stderr: "inherit",
  }).output();
  if (!result.success) throw Error("simctl " + args[0] + " failed");
  return new TextDecoder().decode(result.stdout).trim();
};
let peer: Awaited<ReturnType<typeof connectRoom>> | undefined;
let installed = false;
const controller = new AbortController();
const signal = controller.signal;
let timer: ReturnType<typeof setTimeout> | undefined;
try {
  const lines = host.stdout.pipeThrough(new TextDecoderStream()).pipeThrough(
    new TextLineStream(),
  ).getReader();
  const port = Number((await lines.read()).value?.split(" ").at(-1));
  peer = await connectRoom(folder + "/dan.invite", "127.0.0.1", port);
  const parent = peer.conversations.find((c) => c.title === "#engineering")!;
  const thread = await peer.createConversation("Mobile check", parent.ref[2]);
  await thread.sendMessage(
    "Can you see **this thread** on your phone? @randall [Open Workloop](https://getworkloop.com)",
  );
  const events = thread.events().getReader();
  await sim("install", device, app);
  installed = true;
  const data = await sim("get_app_container", device, bundle, "data");
  const ticket = JSON.parse(
    await Deno.readTextFile(folder + "/randall.invite"),
  );
  await Deno.writeTextFile(
    data + "/Documents/fixture.invite",
    JSON.stringify({ ...ticket, host: "127.0.0.1", port }),
    { mode: 0o600 },
  );
  Deno.env.set("SIMCTL_CHILD_TEST_PORT", String(port));
  await sim("launch", "--terminate-running-process", device, bundle);
  timer = setTimeout(() => controller.abort(), 90000);
  const timeout = new Promise<never>((_, reject) =>
    signal.addEventListener("abort", () => reject(Error("No mobile receipt")))
  );
  const { value } = await Promise.race([events.read(), timeout]);
  if (
    value?.text !== "Sent from iPhone Simulator ✅" ||
    value.authorRef !== "randall"
  ) throw Error("Unexpected mobile message");
  await thread.sendMessage("Got it on Desktop.");
  while (
    !await Deno.stat(data + "/Documents/reconnected").then(
      () => true,
      () => false,
    )
  ) {
    signal.throwIfAborted();
    await new Promise((resolve) => setTimeout(resolve, 200));
  }
  console.log(
    "Verified history, mobile post, private receipt, Desktop reply, automatic reconnect and draft recovery.",
  );
  await new Promise((resolve) => setTimeout(resolve, 1000));
  await sim("io", device, "screenshot", "target/thread.png");
  await sim("terminate", device, bundle);
  await sim("launch", device, bundle);
  while (
    !await Deno.stat(data + "/Documents/replayed").then(() => true, () => false)
  ) {
    signal.throwIfAborted();
    await new Promise((resolve) => setTimeout(resolve, 200));
  }
  await new Promise((resolve) => setTimeout(resolve, 1000));
  await sim("io", device, "screenshot", "target/channels.png");
  console.log(
    "Verified Keychain restore after relaunch, directory replay and forgetting the invitation.",
  );
} finally {
  clearTimeout(timer);
  await peer?.close();
  host.kill();
  await host.status;
  if (installed) await sim("uninstall", device, bundle);
  await Deno.remove(dir, { recursive: true });
}
