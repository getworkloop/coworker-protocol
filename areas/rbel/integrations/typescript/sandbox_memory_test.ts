import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { env } from "node:process";
import { homedir } from "node:os";
import { test } from "node:test";
import { sandboxRunner } from "./sandbox.ts";

const child = await WebAssembly.compile(readFileSync(
  env.RBEL_SANDBOX_WASM ?? homedir() + "/.cache/rbel/rbel-sandbox.wasm",
));

test("a bounded build requires an explicit memory limit", () => {
  for (const maxMemoryPages of [undefined, 127, 128.5, 65537]) {
    assert.throws(() =>
      sandboxRunner(child, new Map(), {
        launches: 1,
        maxBytes: 8,
        maxMemoryPages,
      })
    );
  }
});

for (const timeoutMs of [undefined, 3000]) {
  test(
    "memory exhaustion leaves the next child usable, timeout " + timeoutMs,
    async () => {
      const inputs = new Map<string, [string]>([["large", [
        "x".repeat(256 * 1024),
      ]], ["small", ["hello"]]]);
      const runner = (maxMemoryPages: number) =>
        sandboxRunner(
          child,
          new Map([["echo", { inputs, receiver: "(fn (x) x)" }]]),
          {
            launches: 2,
            maxBytes: 16,
            maxMemoryPages,
            timeoutMs,
            maxSteps: 1_000_000,
          },
        );
      const run = runner(512);
      assert.deepEqual(await runner(1024)(["echo", "large", "16"]), [
        "limit",
        "bytes",
      ]);
      assert.deepEqual(await run(["echo", "large", "16"]), ["limit", "memory"]);
      assert.deepEqual(await run(["echo", "small", "16"]), ["ok", "hello"]);
    },
  );
}
