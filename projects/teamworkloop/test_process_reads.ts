// Run standalone on Unix with the release binary installed at the test path.
import { strict as assert } from "node:assert";
import { dialDesktop, startTestRoom } from "./test_room.ts";

// Exercise the shipping default even if the invoking shell opts out.
Deno.env.delete("TEAMWORKLOOP_PROCESS_READS");
Deno.env.set("TEAMWORKLOOP_READER_TRACE", "1");
const root = Deno.makeTempDirSync();
let stopped = false, secondStopped = false, joining = false;
const timer = setTimeout(() => {
  if (stopped) Deno.kill(pid, "SIGCONT");
  if (secondStopped) Deno.kill(second, "SIGCONT");
  if (joining) Deno.kill(background, "SIGCONT");
  throw Error("process test timeout");
}, 90000);
let pid = 0, second = 0, background = 0;
const starts: string[] = [];
const pool = Promise.withResolvers<void>();
try {
  const host = await startTestRoom(
    root,
    false,
    (line) => {
      if (line.startsWith("Starting read pool ")) starts.push(line);
      const ready = /^Read pool ready (\d+) (\d+) (\d+)$/.exec(line);
      if (ready) {
        pid = Number(ready[1]);
        second = Number(ready[2]);
        background = Number(ready[3]);
        pool.resolve();
      } else console.error(line);
    },
    true,
    true,
    true,
  );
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
    assert.ok(pid > 0 && second > 0 && background > 0);
    // Block catalog and index. One joining peer disconnects, and the
    // survivor pipelines a request that must remain behind its ready frame.
    Deno.kill(background, "SIGSTOP");
    joining = true;
    const first = await dialDesktop(root, host.port, "dan");
    const waiting = await dialDesktop(root, host.port, "dan");
    try {
      await waiting.send(request);
      first.close();
      const started = performance.now();
      await slow.send(request);
      const baseline = await page(slow);
      assert.ok(performance.now() - started < 1000);
      Deno.kill(background, "SIGCONT");
      joining = false;
      while (true) {
        const frame = await waiting.next();
        assert.notEqual(frame[0], "history-page-v1");
        if (frame[0] === "ready") break;
      }
      assert.deepEqual(await page(waiting), baseline);
      console.log("interactive page and pipelined join passed");
    } finally {
      if (joining) Deno.kill(background, "SIGCONT");
      waiting.close();
    }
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

        // A replacement subscription must survive a late result from the
        // retired reader even if both subscriptions target the same room.
        const watch = (key: string) =>
          "history-watch-v1 " + key + " 000000001000000000";
        const retired = crypto.randomUUID(), active = crypto.randomUUID();
        Deno.kill(pid, "SIGSTOP");
        stopped = true;
        await slow.send(watch(retired));
        await slow.send("thread-source-v1 " + barrier + " 1");
        assert.equal((await slow.next())[1], barrier);
        await slow.send(watch(active));
        assert.deepEqual((await slow.next()).slice(0, 4), [
          "history-watch-v1",
          active,
          "ok",
          1,
        ]);
        Deno.kill(pid, "SIGCONT");
        stopped = false;
        await host.b.conversations[0].sendMessage("watch refresh");
        while (true) {
          const f = await slow.next();
          if (f[0] !== "history-watch-v1") continue;
          assert.deepEqual(f.slice(1, 4), [active, "ok", 2]);
          assert.equal(f[6].at(-1)[3], "watch refresh");
          break;
        }
        console.log("watch replacement passed");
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
  assert.deepEqual(starts, ["Starting read pool after writer ready"]);
  const reopened = Promise.withResolvers<void>();
  const restart = await startTestRoom(
    root,
    false,
    (line) => {
      if (line.startsWith("Starting read pool ")) starts.push(line);
      if (line.startsWith("Read pool ready ")) reopened.resolve();
    },
    true,
    true,
    true,
  );
  try {
    await reopened.promise;
    assert.deepEqual(starts.slice(1), [
      "Starting read pool before writer ready",
    ]);
    await restart.a.conversations[0].sendMessage("after restart");
    const peer = await dialDesktop(root, restart.port, "dan");
    try {
      while ((await peer.next())[0] !== "ready") { /* drain */ }
      await peer.send(
        "history-page-v1 " + crypto.randomUUID() + " 000000001000000000",
      );
      const page = await peer.next();
      assert.equal(page[2], "ok");
      assert.equal(page[6].at(-1)[3], "after restart");
    } finally {
      peer.close();
    }
  } finally {
    await restart.close();
  }
} finally {
  clearTimeout(timer);
  Deno.removeSync(root, { recursive: true });
}
