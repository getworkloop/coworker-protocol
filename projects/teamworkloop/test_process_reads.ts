// Run standalone on Unix with the release binary installed at the test path.
import { strict as assert } from "node:assert";
import { dialDesktop, startTestRoom } from "./test_room.ts";

// Exercise the shipping default even if the invoking shell opts out.
Deno.env.delete("TEAMWORKLOOP_PROCESS_READS");
const root = Deno.makeTempDirSync();
let stopped = false, secondStopped = false;
const timer = setTimeout(() => {
  if (stopped) Deno.kill(pid, "SIGCONT");
  if (secondStopped) Deno.kill(second, "SIGCONT");
  throw Error("process test timeout");
}, 90000);
let pid = 0, second = 0;
const pool = Promise.withResolvers<void>();
try {
  const host = await startTestRoom(root, false, (line) => {
    const ready = /^Read pool ready (\d+) (\d+)$/.exec(line);
    if (ready) {
      pid = Number(ready[1]);
      second = Number(ready[2]);
      pool.resolve();
    } else console.error(line);
  });
  try {
    const message = "visible on both snapshots";
    await host.b.conversations[0].sendMessage(message);
    const connect = async (name: string) => {
      const client = await dialDesktop(root, host.port, name);
      while ((await client.next())[0] !== "ready") { /* drain */ }
      return client;
    };
    // Intentionally reuse the receipt across peers.
    const id = crypto.randomUUID();
    const request = "history-page-v1 " + id + " 000000001000000000";
    const page = async (client: Awaited<ReturnType<typeof connect>>) => {
      const frame = await client.next();
      assert.deepEqual(frame.slice(0, 6), [
        "history-page-v1",
        id,
        "ok",
        1,
        1,
        0,
      ]);
      assert.equal(frame[6][0][3], message);
      return frame;
    };
    const slow = await connect("randall");
    await pool.promise;
    assert.ok(pid > 0 && second > 0);
    Deno.kill(pid, "SIGSTOP");
    stopped = true;
    try {
      await slow.send(request);
      // A second command on the same ordered socket proves dispatch.
      const barrier = crypto.randomUUID();
      await slow.send("thread-source-v1 " + barrier + " 1");
      assert.deepEqual((await slow.next()).slice(0, 2), [
        "thread-source-v1",
        barrier,
      ]);
      const start = performance.now();
      const fast = await connect("dan");
      try {
        await fast.send(request);
        const result = await page(fast);
        const elapsed = performance.now() - start;
        console.log("connect through history reply (ms)", elapsed);
        assert.ok(elapsed < 1000);
        // With both slots blocked, the third request must still succeed.
        Deno.kill(second, "SIGSTOP");
        secondStopped = true;
        try {
          await fast.send(request);
          await fast.send("thread-source-v1 " + barrier + " 1");
          assert.equal((await fast.next())[1], barrier);
          const third = await connect("randall");
          try {
            await third.send(request);
            assert.deepEqual(await page(third), result);
          } finally {
            third.close();
          }
        } finally {
          Deno.kill(second, "SIGCONT");
          secondStopped = false;
        }
        assert.deepEqual(await page(fast), result);
        await new Promise((resolve) =>
          setTimeout(resolve, 30000 - (performance.now() - start))
        );
        Deno.kill(pid, "SIGCONT");
        stopped = false;
        assert.deepEqual(await page(slow), result);
        console.log("both pages matched after 30s stall");

        // The last completed reader is first in the idle stack. Advance
        // the writer while that reader cannot acknowledge its next pin.
        Deno.kill(pid, "SIGSTOP");
        stopped = true;
        await slow.send(request);
        await slow.send("thread-source-v1 " + barrier + " 1");
        assert.equal((await slow.next())[1], barrier);
        await host.b.conversations[0].sendMessage("advance the log");
        Deno.kill(pid, "SIGCONT");
        stopped = false;
        while (true) {
          const frame = await slow.next();
          if (frame[0] !== "history-page-v1") continue;
          assert.deepEqual(frame.slice(1, 3), [id, "ok"]);
          assert.equal(frame[6].at(-1)[3], "advance the log");
          break;
        }
        console.log("stale pin retried on writer");
      } finally {
        fast.close();
      }
    } finally {
      if (stopped) Deno.kill(pid, "SIGCONT");
      slow.close();
    }
  } finally {
    await host.close();
  }
} finally {
  clearTimeout(timer);
  Deno.removeSync(root, { recursive: true });
}
