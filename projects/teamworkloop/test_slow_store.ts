// Pause only the store of a disposable host. Requires pgrep.
import { strict as assert } from "node:assert";
import { startTestRoom } from "./test_room.ts";

const root = Deno.makeTempDirSync();
Deno.env.set("TMPDIR", root);
Deno.env.set("TEAMWORKLOOP_STORE_SAMPLE", "1");
const logs: string[] = [];
try {
  const pair = await startTestRoom(root, false, (line) => logs.push(line));
  try {
    const { stdout, success } = new Deno.Command("pgrep", {
      args: ["-P", String(pair.hostPid), "-f", "rbel-log --project "],
    }).outputSync();
    const pid = Number(new TextDecoder().decode(stdout).trim());
    assert(success && Number.isSafeInteger(pid) && pid > 1);
    const chat = pair.a.conversations[0];
    const text = "private test message";
    const started = performance.now();
    Deno.kill(pid, "SIGSTOP");
    const pending = chat.sendMessage(text);
    try {
      const event = Deno.build.os === "darwin" ? "store_sample" : "slow_store";
      while (!logs.some((line) => line.includes('"event":"' + event + '"'))) {
        assert(performance.now() - started < 30000, logs.join("\n"));
        await new Promise((resolve) => setTimeout(resolve, 50));
      }
    } finally {
      Deno.kill(pid, "SIGCONT");
    }
    assert.equal((await (await pending).completion).text, text);
    await chat.sendMessage("still connected");
    const events = logs.filter((line) => line.startsWith("{")).map((line) =>
      JSON.parse(line)
    );
    const metric = events.find((row) =>
      row.event === "store_timing" && row.operation === "send"
    );
    assert(metric.storeMs >= 9999 && metric.lineWaitMs >= 0);
    const slow = events.filter((row) => row.event === "slow_store");
    assert.equal(slow.length, 1);
    assert.equal(slow[0].operation, "send");
    assert.equal(slow[0].pid, pid);
    assert(slow[0].elapsedMs >= 9999);
    assert(!logs.join("").includes(text));
    if (Deno.build.os === "darwin") {
      const { path } = events.find((row) => row.event === "store_sample");
      assert(path.startsWith(root + "/workloop-store-"));
      assert(Deno.readTextFileSync(path).includes("rbel-log"));
      assert.equal(Deno.statSync(path).mode! & 0o077, 0);
    }
    console.log("Store resumed after warning at", slow[0].elapsedMs, "ms");
  } finally {
    await pair.close();
  }
} finally {
  Deno.removeSync(root, { recursive: true });
}
