import assert from "node:assert/strict";
import { test } from "node:test";
import { wasm } from "./fixture.ts";
import { type SandboxProgram, sandboxRunner } from "./sandbox.ts";

const query = ["read", "key", "64", "query"];
const inputs = new Map([["key", ["key"] as const]]);
const read = '(fn (x) (rbel/capability "query" x))';

for (const timeoutMs of [undefined, 15000]) {
  test(
    "revoke a wait and reuse the only slot, timeout " + timeoutMs,
    async () => {
      const entered = Promise.withResolvers<AbortSignal>();
      const late = Promise.withResolvers<string>();
      const fresh = Promise.withResolvers<string>();
      const second = Promise.withResolvers<void>();
      let calls = 0;
      const program: SandboxProgram = {
        inputs,
        receiver: read,
        grants: new Map([["query", (key, signal) => {
          assert.equal(key, "key");
          if (++calls === 1) {
            entered.resolve(signal);
            return late.promise;
          }
          second.resolve();
          return fresh.promise;
        }]]),
      };
      const run = sandboxRunner(wasm, new Map([["read", program]]), {
        launches: 2,
        maxActive: 1,
        maxBytes: 64,
        timeoutMs,
      });
      const owner = new AbortController();
      const first = run(query, owner.signal);
      const signal = await Promise.race([
        entered.promise,
        first.then((v) => {
          throw Error("expected a parked query, got " + v);
        }),
      ]);
      assert.deepEqual(await run(query), ["limit", "busy"]);
      owner.abort();
      assert.deepEqual(await first, ["failed", "cancelled"]);
      assert(signal.aborted);
      const next = run(query);
      await Promise.race([
        second.promise,
        next.then((v) => {
          throw Error("expected fresh wait, got " + v);
        }),
      ]);
      late.resolve("stale");
      fresh.resolve("fresh");
      assert.deepEqual(await next, ["ok", "fresh"]);
      assert.equal(calls, 2);
      await run.close();
    },
  );
}

test("a blocked sibling and exhausted fuel leave a live receiver, without replay", async () => {
  let calls = 0;
  const parked = Promise.withResolvers<void>();
  const resolve = Promise.withResolvers<string>();
  const programs = new Map<string, SandboxProgram>([
    ["read", {
      inputs,
      receiver: read,
      grants: new Map([["query", () => {
        calls++;
        parked.resolve();
        return resolve.promise;
      }]]),
    }],
    ["loop", { inputs, receiver: "(fn (x) (while t 1))" }],
    ["echo", { inputs, receiver: "(fn (x) x)" }],
  ]);
  const run = sandboxRunner(wasm, programs, {
    launches: 3,
    maxActive: 3,
    maxBytes: 64,
    maxSteps: 2_000_000,
    quantum: 16384,
  });
  const blocked = run(query);
  await Promise.race([
    parked.promise,
    blocked.then((v) => {
      throw Error("expected query, got " + v);
    }),
  ]);
  const order: string[] = [];
  const spin = run(["loop", "key", "64"]).then((v) => {
    order.push("limit");
    return v;
  });
  assert.deepEqual(await run(["echo", "key", "64"]), ["ok", "key"]);
  order.push("echo");
  assert.deepEqual(await spin, ["limit", "steps"]);
  assert.deepEqual(order, ["echo", "limit"]);
  resolve.resolve("fresh");
  assert.deepEqual(await blocked, ["ok", "fresh"]);
  assert.equal(calls, 1);
  await run.close();
});

test("yield boundaries preserve typed replies and one effect per call", async () => {
  const effects: unknown[] = [];
  const program: SandboxProgram = {
    inputs,
    receiver: `(fn (x)
      (let y (rbel/capability 'query (list x "second"))
        (rbel/capability 'query (first y))))`,
    grants: new Map([["query", (value) => {
      effects.push(value);
      return value;
    }]]),
  };
  for (const quantum of [1024, 65536]) {
    const run = sandboxRunner(wasm, new Map([["read", program]]), {
      launches: 1,
      maxBytes: 64,
      maxCalls: 2,
      maxSteps: 2_000_000,
      quantum,
    });
    assert.deepEqual(await run(query), ["ok", "key"]);
    assert.deepEqual(effects.splice(0), [["key", "second"], "key"]);
    await run.close();
  }
});
