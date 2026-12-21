// Inspect only direct children of the disposable host. Requires pgrep.
import { startTestRoom } from "./test_room.ts";

function children(host: number, pattern: string) {
  const { code, stdout } = new Deno.Command("pgrep", {
    args: ["-P", String(host), "-f", pattern],
  }).outputSync();
  if (code === 1) return [];
  if (code !== 0) throw Error("Cannot inspect test host");
  return new TextDecoder().decode(stdout).trim().split(/\s+/).map(Number);
}

const workers = (host: number) => children(host, "/codex-hosted[.]rbel[.]md");
const providers = (host: number) => children(host, "/fake_codex[.]ts");

for (const mode of ["off", "claim", "exit"]) {
  const root = Deno.makeTempDirSync();
  try {
    if (mode === "off") Deno.env.set("TEAMWORKLOOP_PRESTART_WORKER", "0");
    else Deno.env.delete("TEAMWORKLOOP_PRESTART_WORKER");
    const pair = await startTestRoom(root);
    try {
      const before = workers(pair.hostPid);
      if (before.length !== (mode === "off" ? 0 : 1)) {
        throw Error("Unexpected idle worker count");
      }
      if (providers(pair.hostPid).length) throw Error("Provider started early");
      if (mode === "exit") {
        if (!Number.isSafeInteger(before[0]) || before[0] <= 1) {
          throw Error("Invalid worker PID");
        }
        Deno.kill(before[0], "SIGTERM");
        const deadline = Date.now() + 5000;
        while (workers(pair.hostPid).length) {
          if (Date.now() > deadline) throw Error("Idle worker did not exit");
          await new Promise((resolve) => setTimeout(resolve, 25));
        }
      }
      const response = await pair.a.conversations[0].sendMessage(
        "@assistant hello",
      );
      if (
        (await response.completion).text !== "Reviewed the launch." ||
        providers(pair.hostPid).length !== 1
      ) {
        throw Error("Expected a reply from the on-demand provider");
      }
      const after = workers(pair.hostPid);
      if (
        after.length !== 1 || (after[0] === before[0]) !== (mode === "claim")
      ) {
        throw Error("Expected one assigned worker in mode " + mode);
      }
    } finally {
      await pair.close();
    }
  } finally {
    Deno.removeSync(root, { recursive: true });
  }
}
