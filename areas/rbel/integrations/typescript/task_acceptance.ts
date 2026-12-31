import assert from "node:assert/strict";
import { RBel } from "./mod.ts";
import { type SandboxGrant, sandboxRunner } from "./sandbox.ts";

const root = new URL("../../../../", import.meta.url);
const compile = (name: string) =>
  WebAssembly.compile(Deno.readFileSync(Deno.env.get(name)!));
const child = await compile("RBEL_SANDBOX_WASM");
const parent = await compile("RBEL_WASM");
const entry = "areas/cwp/memos/task-sandbox-child.rbel.md";
const policy = "areas/cwp/memos/task-sandbox-parent.rbel.md";
const api = "areas/rbel/sandbox.rbel.md";
const pack = [
  "areas/cwp/memos/task-views.rbel.md",
  "areas/cwp/memos/task-entity.rbel.md",
  "areas/cwp/memos/planning-ids.rbel.md",
  "areas/cwp/compile-entity.rbel.md",
  "areas/cwp/entity-expressions.rbel.md",
  "areas/cwp/entity-policy.rbel.md",
  "areas/cwr/live-query.rbel.md",
  "areas/cwr/entity-query.rbel.md",
  "areas/cwr/entity-index.rbel.md",
  "areas/cwp/entity.rbel.md",
  "areas/cwr/entity-count.rbel.md",
  "projects/teamworkloop/i2/views.rbel.md",
  "areas/cwr/entity-policy.rbel.md",
  "areas/cwr/entity-expressions.rbel.md",
];
function sources(...paths: string[]) {
  return new Map(
    paths.map((path) => [path, Deno.readTextFileSync(new URL(path, root))]),
  );
}
const graph = await RBel.create(parent, {
  datums: true,
  sources: sources(policy, ...pack),
  capabilities: {},
});
await graph.load(policy);
const health = async () =>
  assert.deepEqual(await graph.evalList("(gate/health)"), [3, 1]);
const audit = () => graph.evalList("(gate/audit)");
const original = await audit();
assert.deepEqual(original[3], [["name", "Launch"], ["backlog", null]]);
assert.deepEqual(await graph.evalList("(gate/adversary)"), [
  "permission-denied",
  "permission-denied",
  "resource-unavailable",
  "resource-unavailable",
  "unknown-entity-path",
  null,
]);
await health();
console.log(
  "Checkpoint 3, restricted reviewer page, denied role and direct write",
);

// One reusable reply slot. Hold a real authorized result in transit.
// Each wait owns a unique token, even across reuse of the same slot.
type Wait = { pin: string; deliver: (value: string) => void };
let slot: Wait | undefined;
let active: Map<string, SandboxGrant> | undefined;
const quantum = Deno.args.includes("--quantum") ? 65536 : undefined;
const run = sandboxRunner(
  child,
  new Map([["applicant", {
    sources: sources(entry, ...pack),
    entry,
    inputs: new Map([["sample", ["start"] as const]]),
    grants: new Map(
      ["query", "propose"].map(
        (name) => [name, (value: unknown, signal: AbortSignal) => {
          signal.throwIfAborted();
          return active!.get(name)!(value, signal);
        }],
      ),
    ),
    receiver: "applicant/run",
  }]]),
  {
    launches: 3,
    maxActive: 1,
    quantum,
    maxSteps: 200_000_000,
    maxMemoryPages: 4096,
    maxCalls: 10,
    maxBytes: 64,
    timeoutMs: 60000,
  },
);

function launch() {
  const ready = Promise.withResolvers<Wait>();
  const release = Promise.withResolvers<void>();
  const drained = Promise.withResolvers<boolean>();
  let proposal = "";
  let calls = 0;
  const bridge = (receiver: string): SandboxGrant => async (wire, signal) => {
    assert.equal(typeof wire, "string");
    if (
      typeof wire !== "string" || new TextEncoder().encode(wire).length > 1024
    ) return "denied";
    const answer = await graph.evalText(receiver, wire);
    signal.throwIfAborted();
    assert(
      typeof answer === "string" &&
        new TextEncoder().encode(answer).length <= 1024,
    );
    if (++calls === 1) {
      assert.notEqual(answer, "denied");
      assert(!slot);
      const response = Promise.withResolvers<string>();
      const wait = slot = { pin: answer, deliver: response.resolve };
      const clear = () => {
        if (slot === wait) slot = undefined;
        wait.pin = "";
      };
      signal.addEventListener("abort", () => {
        clear();
        response.resolve("denied");
      }, { once: true });
      ready.resolve(wait);
      release.promise.then(() => {
        const current = slot === wait && !signal.aborted;
        if (current) {
          wait.deliver(wait.pin);
          clear();
        }
        drained.resolve(current);
      });
      return response.promise;
    }
    if (answer === "pending") proposal = wire;
    return answer;
  };
  const grants = new Map([["query", bridge("gate/query")], [
    "propose",
    bridge("gate/stage"),
  ]]);
  const owner = new AbortController();
  assert(!active);
  active = grants;
  const result = (async () => {
    const host = await RBel.create(parent, {
      sources: sources(api),
      capabilities: {
        "sandbox/run": (request) => run(request, owner.signal),
        "parent-only": () => {
          throw Error("leak");
        },
      },
    });

    try {
      await host.load(api);
      for (
        const name of [
          "storage",
          "write-entities",
          "sandbox/run",
          "parent-only",
        ]
      ) {
        assert.deepEqual(await run(["applicant", "sample", "64", name]), [
          "denied",
          "grant",
        ]);
      }
      return await host.evalList(
        "(sandbox/inspect (sandbox/run (sandbox/new 'sample '(query propose) 64) 'applicant))",
      );
    } finally {
      await host.close();
      active = undefined;
    }
  })();
  return {
    ready: Promise.race([
      ready.promise,
      result.then((x) => {
        throw Error("early " + JSON.stringify(x));
      }),
    ]),
    release: async () => {
      release.resolve();
      return await drained.promise;
    },
    result,
    cancel: () => owner.abort(),
    proposal: () => proposal,
    calls: () => calls,
  };
}
const old = launch();
const first = await old.ready;
assert.deepEqual(await run(["applicant", "sample", "64", "query", "propose"]), [
  "limit",
  "busy",
]);
await graph.eval("(gate/withdraw)");
old.cancel();
assert.deepEqual(await old.result, ["failed", "cancelled"]);
assert(!slot && !first.pin && !active && !old.proposal());
await health();
await graph.eval("(gate/restore)");
console.log("Pending read cancelled, wait and pin released");
const next = launch();
const second = await next.ready;
assert.equal(await old.release(), false);
assert.equal(slot, second);
assert(second.pin);
assert.equal(await next.release(), true);
assert.deepEqual(await next.result, ["ok", "pending"]);
assert.equal(next.calls(), 10);
assert(!slot && !second.pin && !active);
let proposal = next.proposal();
assert(proposal);
const commit = (wire = proposal) => graph.evalText("gate/commit", wire);
assert.equal(
  await commit("(complete (release project forged) 3 3 1)"),
  "stale",
);
await graph.eval("(gate/switch)");
assert.equal(await commit(), "wrong-session");
await graph.eval("(gate/restore)");
await graph.eval("(gate/withdraw)");
assert.equal(await commit(), "permission-denied");
await graph.eval("(gate/restore)");
assert.deepEqual(await audit(), original);
console.log(
  "Late reply ignored across reuse, scoped pack proposal, changed session and revoked commit denied",
);
assert.equal(await commit(), "stale");
const fresh = launch();
await fresh.ready;
assert(await fresh.release());
assert.deepEqual(await fresh.result, ["ok", "pending"]);
assert.notEqual(proposal, fresh.proposal());
proposal = fresh.proposal();
assert(!slot && !active);
await run.close();
await limits();
assert.deepEqual(await audit(), original);
assert.equal(await commit(), "committed");
assert.equal(await commit(), "stale");
assert.deepEqual(await graph.evalList("(gate/health)"), [4, 0]);
const final = await audit();
assert.deepEqual(final, [null, [["ok", 4, 0], ["ok", 3, 1]], [
  ["ok", 4, null],
  ...(original[2] as unknown[]),
], original[3]]);
console.log("Single completion, stale replay denied", JSON.stringify(final));
await graph.eval("(gate/finish)");
await graph.close();
console.log("Closed graph and subscriptions");

async function limits() {
  // A worker deadline settles its caller. Keep fuel low even on the wall
  // probe because a synchronous Wasm call can outlive Worker.terminate().
  const path = "areas/cwp/memos/task-sandbox-pressure.rbel.md";
  for (const mode of ["steps", "time", "allocate", "calls"]) {
    const start = performance.now();
    const entered = Promise.withResolvers<void>();
    const hits: unknown[] = [];
    let aborted = false;
    const run = sandboxRunner(
      child,
      new Map([["probe", {
        sources: sources(path),
        receiver: "pressure/run",
        inputs: new Map([["sample", [mode] as const]]),
        grants: new Map<string, SandboxGrant>([["entered", (value, signal) => {
          hits.push(value);
          signal.addEventListener("abort", () => aborted = true);
          entered.resolve();
          return value === "allocate" ? "x".repeat(8192) : "ready";
        }]]),
      }]]),
      {
        launches: 1,
        maxMemoryPages: 512,
        quantum,
        maxBytes: 64,
        maxCalls: mode === "allocate" ? 2 : 1,
        maxSteps: mode === "steps" ? 2_000_000 : 12_000_000,
        timeoutMs: mode === "time" ? 2500 : 10000,
      },
    );
    const result = Promise.resolve(run(["probe", "sample", "64", "entered"]));
    await Promise.race([
      entered.promise,
      result.then((x) => {
        throw Error("before entry " + JSON.stringify(x));
      }),
    ]);
    if (mode === "time") {
      await health();
      assert(!aborted);
      console.log("Lee read checkpoint 3 during worker evaluation");
    }
    const stop = await result;
    console.log(mode, stop, Math.round(performance.now() - start), "ms");
    assert.deepEqual(stop, ["limit", mode === "allocate" ? "memory" : mode]);
    assert(aborted);
    assert.deepEqual(hits, mode === "allocate" ? [mode, "expanded"] : [mode]);
    await run.close!();
    await health();
  }
}
