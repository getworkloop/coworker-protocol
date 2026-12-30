import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { env } from "node:process";
import { homedir } from "node:os";
import { wasm } from "./fixture.ts";
import { RBel } from "./mod.ts";
import { type SandboxProgram, sandboxRunner } from "./sandbox.ts";

const child = await WebAssembly.compile(readFileSync(
  env.RBEL_SANDBOX_WASM ?? homedir() + "/.cache/rbel/rbel-sandbox.wasm",
));
const sources = new Map(
  ["sandbox.rbel.md", "sandbox-preview.rbel.md"].map(
    (path) => [
      path,
      readFileSync(new URL("../../" + path, import.meta.url), "utf8"),
    ],
  ),
);
const graph = '("experiment" 7 "Replay" ("First"))';
const actions =
  '((send-message "experiment" "Hello") (set-title "experiment" "Replay results"))';
const ready = '(ready "experiment" 7 ' + actions + ")";

async function fixture() {
  const titles = new Map([["experiment", "Replay"], ["other", "Separate"]]);
  const reads: unknown[] = [];
  // Delegate one title lookup. The host alone chooses its scope.
  const proposer: SandboxProgram = {
    inputs: new Map(),
    maxInputBytes: 64,
    grants: new Map([["read-title", (target) => {
      if (target !== "experiment") return "unavailable";
      reads.push(target);
      return titles.get(target);
    }]]),
    receiver: `(fn (target)
      (let title (rbel/capability 'read-title target)
        (list (list 'send-message target "Hello")
              (list 'set-title target (append title " results")))))`,
  };
  const runner = sandboxRunner(child, new Map([["propose", proposer]]), {
    launches: 2,
    maxSteps: 1_000_000,
    maxMemoryPages: 512,
    maxBytes: 512,
    maxCalls: 1,
    timeoutMs: 3000,
  });
  const parent = await RBel.create(wasm, {
    datums: true,
    sources,
    capabilities: { "sandbox/run": runner },
  });
  try {
    for (const path of sources.keys()) await parent.load(path);
    await parent.eval(`(do (set graph '${graph}) 1)`);
    return { parent, reads };
  } catch (e) {
    await parent.close();
    throw e;
  }
}

test("preview, discard, apply once and reject stale approval", async () => {
  const { parent, reads } = await fixture();
  try {
    const review = () =>
      parent.eval(`(rbel/capability 'write-datum
      (preview/review graph (preview/request graph 'propose)))`);
    const first = await review();
    assert.equal(first, ready);
    assert.deepEqual(reads, ["experiment"]);
    const current = () => parent.eval("(rbel/capability 'write-datum graph)");
    assert.equal(await current(), graph);
    // Pass the saved review as data. The trusted parent selects the decision.
    const decide = (reviewed: unknown, choice: "approve" | "discard") =>
      parent.evalText(
        `(fn (saved)
         (let result (preview/decide graph (rbel/capability 'read-datum saved) '${choice})
           (do (set graph (second result)) (symbol-to-text (first result)))))`,
        reviewed as string,
      );
    assert.equal(await decide(first, "discard"), "discarded");
    assert.equal(await current(), graph);
    const reviewed = await review();
    assert.equal(reviewed, ready);
    assert.equal(await decide(reviewed, "approve"), "applied");
    const updated = '("experiment" 8 "Replay results" ("First" "Hello"))';
    assert.equal(await current(), updated);
    assert.equal(await decide(reviewed, "approve"), "stale");
    assert.equal(await current(), updated);
    assert.deepEqual(reads, ["experiment", "experiment"]);
  } finally {
    await parent.close();
  }
});

test("reject the complete batch for wrong scope, malformed actions or failed runs", async () => {
  const { parent, reads } = await fixture();
  try {
    for (
      const reply of [
        "(limit time)",
        "(ok 1)",
        "(ok ())",
        '(ok ((send-message "experiment" "Hello") (set-title "other" "New")))',
        '(ok ((send-message "experiment" "Hello") ("set-title" "experiment" "New")))',
        '(ok ((send-message "experiment" "Hello") (set-title "experiment" "New" 0)))',
        '(ok ((send-message "experiment" "Hello") (publish "experiment" "New")))',
      ]
    ) {
      assert.equal(
        await parent.evalText(
          `(fn (data) (rbel/capability 'write-datum
        (preview/review graph (rbel/capability 'read-datum data))))`,
          reply,
        ),
        "(rejected)",
      );
    }
    assert.equal(
      await parent.eval(`(rbel/capability 'write-datum (sandbox/inspect
      (sandbox/run (sandbox/with-data "experiment" '(set-title) 512) 'propose)))`),
      "(denied grant)",
    );
    assert.deepEqual(reads, []);
    assert.equal(
      await parent.eval("(rbel/capability 'write-datum graph)"),
      graph,
    );
  } finally {
    await parent.close();
  }
});

test("the delegated title reader only sees the host-selected conversation", async () => {
  const { parent, reads } = await fixture();
  try {
    const answer = await parent.eval(`(rbel/capability 'write-datum
      (sandbox/inspect (sandbox/run (sandbox/with-data "other" '(read-title) 512) 'propose)))`);
    assert.equal(
      answer,
      '(ok ((send-message "other" "Hello") (set-title "other" "unavailable results")))',
    );
    assert.deepEqual(reads, []);
  } finally {
    await parent.close();
  }
});
