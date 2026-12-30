import assert from "node:assert/strict";
import { RoomViews } from "./views.ts";

Deno.test("room subscriptions check revocation, identity, cancellation and concurrent commit", async () => {
  const views = new RoomViews();
  const abort = new AbortController();
  let version = "1", reads = 0;
  const s = {
    principal: "one",
    device: "device",
    graph: "team",
    signal: abort.signal,
    current: () => true,
    transact: () => {
      reads++;
      return Promise.resolve({ version, controls: [] });
    },
  };
  const live = views.subscribe(s, "a", "1");
  views.unsubscribe({ ...s, device: "other" }, "a");
  version = "2";
  views.committed("team");
  assert.equal((await live)?.version, "2");
  assert.equal(reads, 2);
  const cancelled = views.subscribe(s, "b", "2");
  views.unsubscribe(s, "b");
  assert.equal(await cancelled, null);
  const revoked = views.subscribe(s, "c", "2");
  abort.abort();
  await assert.rejects(revoked);
  await assert.rejects(views.open(s));
  await assert.rejects(
    views.open({
      ...s,
      signal: new AbortController().signal,
      current: () => false,
    }),
  );
  views.close();
});

Deno.test("unsubscribe or loss of authority during reauthorization suppresses delivery", async () => {
  for (const mode of ["cancel", "revoke"]) {
    const views = new RoomViews();
    const read = Promise.withResolvers<void>();
    const finish = Promise.withResolvers<void>();
    let access = true, initial = true;
    const session = {
      principal: "actor",
      device: "d",
      graph: "g",
      signal: new AbortController().signal,
      current: () => access,
      async transact() {
        if (initial) {
          initial = false;
          return { version: "1", controls: [] };
        }
        read.resolve();
        await finish.promise;
        return { version: "2", controls: [["private"]] };
      },
    };
    const pending = views.subscribe(session, "id", "1");
    views.committed("g");
    await read.promise;
    if (mode === "cancel") views.unsubscribe(session, "id");
    else access = false;
    finish.resolve();
    if (mode === "cancel") assert.equal(await pending, null);
    else await assert.rejects(pending);
    views.close();
  }
});
