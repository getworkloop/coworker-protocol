// Run after building rbel-log, with TEAMWORKLOOP_TITLE_WASM set to the
// absolute path of the metered title program. Use a disposable Desktop room.
import assert from "node:assert/strict";
import { DatabaseSync } from "node:sqlite";
import { startTestRoom } from "./test_room.ts";

type Pair = Awaited<ReturnType<typeof startTestRoom>>;
type Chat = Pair["a"]["conversations"][number];
type Call = { status_code: number; body: Record<string, unknown> };
type Trace = { titleListed: boolean; results: Call[] };
type Step = ["read" | "create" | "title", object, number?];

const wasm = Deno.env.get("TEAMWORKLOOP_TITLE_WASM");
assert(wasm && wasm.startsWith("/") && Deno.statSync(wasm).isFile);
Deno.env.delete("TEAMWORKLOOP_TITLE_WASM");
Deno.env.delete("TEAMWORKLOOP_UUID_REFS");
Deno.env.delete("TEAMWORKLOOP_CODEX_WORKSPACE");
const root = Deno.makeTempDirSync(), folder = root + "/room";
const records = root + "/budget-actions.jsonl";
const provider = import.meta.dirname + "/test_budget_provider.ts";
const quote = (s: string) => "'" + s.replaceAll("'", "'\\''") + "'";
const unit = "rbel_wasm_dispatch", maximum = 10000;
const request = { request_id: "read", max_steps: maximum };
const read: Step = ["read", {}], title: Step = ["title", request];
const blocked: Step = ["title", request, 403];
const create = (
  amount: number,
  code = 200,
): Step => ["create", { amount }, code];
const totals = (used: number, amount?: number) =>
  amount === undefined
    ? { unit, used }
    : { unit, used, amount, remaining: amount - used };

async function withRoom<T>(test: (pair: Pair) => Promise<T>) {
  const pair = await startTestRoom(root);
  try {
    // Replace the stock scripted provider before posting any messages.
    Deno.writeTextFileSync(
      root + "/codex",
      "#!/bin/sh\nexec " + quote(Deno.execPath()) +
        " run --cached-only --no-lock --allow-env=CODEX_HOME --allow-write=" +
        quote(records) + " " + quote(provider) + ' "$@"\n',
    );
    return await test(pair);
  } finally {
    await pair.close();
  }
}

const traces = (): Trace[] =>
  Deno.readTextFileSync(records).trim().split("\n").filter(Boolean).map((s) =>
    JSON.parse(s)
  );

async function post(chat: Chat, key: string, steps: Step[]) {
  const inputs = steps.map(([action, input]) => [action, input]);
  const text = "@assistant budget " + JSON.stringify(inputs);
  const sent = await chat.sendMessage(text, key);
  const reply = await sent.completion;
  assert.equal(reply.replyToMessageRef?.[2], sent.messageRef[2]);
  assert.equal(reply.conversationRef[2], chat.ref[2]);
  assert.equal(reply.authorRef, "assistant");
  return { source: sent.messageRef[2], reply: reply.ref[2], text: reply.text };
}

async function invoke(
  chat: Chat,
  key: string,
  steps: Step[],
) {
  const before = traces().length;
  const outcome = await post(chat, key, steps);
  const log = traces();
  assert.equal(log.length, before + 1, "one provider turn per Desktop request");
  const { titleListed, results } = log[before];
  assert.deepEqual(
    results.map((r) => r.status_code),
    steps.map((s) => s[2] ?? 200),
    key,
  );
  assert.equal(titleListed, !steps.includes(blocked), key);
  for (const { status_code, body } of results) {
    if (status_code !== 200) assert.deepEqual(Object.keys(body), ["error"]);
  }
  return { outcome, bodies: results.map((r) => r.body) };
}

function settled(body: Call["body"], title: string) {
  const spent = Number(body.spent);
  assert(Number.isSafeInteger(spent) && spent > 0 && spent <= maximum);
  const receipt = {
    request_id: request.request_id,
    state: "settled",
    title,
    spent,
  };
  assert.deepEqual(body, receipt);
  return receipt;
}

// Independently project committed versions from the graph, including batches.
function graph() {
  const db = new DatabaseSync(folder + "/launch.sqlite", { readOnly: true });
  const charges = [], budgets = [], usage = [];
  try {
    for (
      const { entry } of db.prepare(
        "SELECT entry FROM log WHERE position > 1 ORDER BY position",
      ).iterate()
    ) {
      const record = JSON.parse(String(entry));
      const commits = record[1][1] === "batch" ? record.slice(2) : [record];
      for (const commit of commits) {
        assert.equal(commit[1][1], "commit");
        for (const row of commit[3]?.slice(1) ?? []) {
          const kind = row[1][2][1];
          if (!["title-charge", "budget", "usage"].includes(kind)) continue;
          assert(
            row[5],
            "budget, usage and charge records require a definition pin",
          );
          assert.deepEqual(row[3], ["list", ["symbol", "randall"]]);
          const data: Record<string, unknown> = {};
          for (const [, key, value] of row[4].slice(1)) {
            data[key[1]] = Array.isArray(value) ? Number(value[1]) : value;
          }
          const id = Number(row[1][3][1]);
          if (kind === "budget") {
            assert.deepEqual(data, {
              scope: id,
              amount: data.amount,
              unit,
              creator: "randall",
            });
            budgets.push([id, data.amount]);
          } else if (kind === "usage") {
            assert.equal(id, Number(row[2][1]));
            usage.push({ version: row[2][1], data });
          } else {
            charges.push({ id, version: row[2][1], data });
          }
        }
      }
    }
    return { charges, budgets, usage };
  } finally {
    db.close();
  }
}

function checkCharge(
  rows: ReturnType<typeof graph>["charges"],
  scope: number,
  source: number,
  receipt: ReturnType<typeof settled>,
) {
  assert.deepEqual(rows.map((r) => r.data.state), [
    "claimed",
    "measured",
    "settled",
  ]);
  assert.equal(new Set(rows.map((r) => r.id)).size, 1);
  assert.equal(new Set(rows.map((r) => r.version)).size, 3);
  for (const { data } of rows) {
    assert.equal(data.scope, scope);
    assert.equal(data.source, source);
    assert.equal(data.title, receipt.title);
    assert.equal(data.request_id, receipt.request_id);
    assert.equal(data.maximum, maximum);
    assert.equal(data.decision, "test-1");
    assert.equal(data.program_grant, 1);
    assert(!("spend_grant" in data));
  }
  assert.equal(rows[1].data.remaining, maximum - receipt.spent);
  assert.equal(rows[2].data.remaining, rows[1].data.remaining);
  return maximum - Number(rows[2].data.remaining);
}

async function run(wasm: string) {
  Deno.writeTextFileSync(records, "");
  const { parent, left, right, outside } = await withRoom(async ({ a }) => {
    const parent = (await a.createConversation("Project", 1)).ref[2];
    const left = (await a.createConversation("Design review", parent)).ref[2];
    const right = (await a.createConversation("Launch notes", parent)).ref[2];
    const other = await a.createChannel!("#outside", "other");

    // With neither a Wasm file nor a title policy, budgets already work.
    const off = await invoke(other, "disabled", [
      blocked,
      read,
      create(-1, 400),
      ["create", { amount: 0, scope: left }, 400],
      ["read", { scope: left }, 400],
      create(0),
      create(0),
      create(1, 409),
      read,
    ]);
    assert.equal(off.outcome.text, "403");
    assert.deepEqual(off.bodies[1], totals(0));
    for (const i of [5, 6, 8]) assert.deepEqual(off.bodies[i], totals(0, 0));
    return { parent, left, right, outside: other.ref[2] };
  });
  assert.deepEqual(graph(), {
    charges: [],
    budgets: [[outside, 0]],
    usage: [],
  });

  Deno.writeTextFileSync(
    folder + "/title-budget.json",
    JSON.stringify({
      issuer: "randall",
      decision: "test-1",
      valid_from: 1,
      expires_at: 4102444800000,
      program_scope: parent,
    }),
  );
  Deno.env.set("TEAMWORKLOOP_TITLE_WASM", wasm);
  const room = (peer: Pair["a"], id: number) =>
    peer.conversations.find((c) => c.ref[2] === id)!;
  const steps: Step[] = [
    title,
    title,
    ["title", { ...request, max_steps: maximum - 1 }, 409],
    ["title", { ...request, scope: right }, 400],
    read,
    create(0),
    read,
  ];

  const runs = await withRoom(async ({ a, b }) => {
    const other = await invoke(room(a, outside), "outside", [blocked, read]);
    assert.equal(other.outcome.text, "403");
    assert.deepEqual(other.bodies[1], totals(0, 0));

    // The first read has no budget on its path. Both the leaf and parent
    // must include it when the member subsequently creates their budgets.
    const chat = room(a, left);
    const first = await invoke(chat, "first", steps);
    assert.equal(first.outcome.text, chat.title);
    const receipt = settled(first.bodies[0], chat.title);
    assert.deepEqual(first.bodies[1], receipt);
    assert.deepEqual(first.bodies.slice(4), [
      totals(receipt.spent),
      totals(receipt.spent, 0),
      totals(receipt.spent, 0),
    ]);
    const project = await invoke(room(a, parent), "project", [
      read,
      create(1),
      create(1),
      create(2, 409),
      read,
    ]);
    assert.deepEqual(project.bodies[0], totals(receipt.spent));
    for (const i of [1, 2, 4]) {
      assert.deepEqual(project.bodies[i], totals(receipt.spent, 1));
    }
    assert(Number(project.bodies[4].remaining) < 0);

    // Already over both budgets, the worker still measures a new response.
    const again = await invoke(chat, "again", [title, read]);
    const second = settled(again.bodies[0], chat.title);
    assert.equal(again.outcome.text, chat.title);
    assert.deepEqual(again.bodies[1], totals(receipt.spent + second.spent, 0));

    // Another member can invoke the assistant in an unbudgeted sibling.
    const sibling = room(b, right);
    const next = await invoke(sibling, "sibling", [title, read]);
    const third = settled(next.bodies[0], sibling.title);
    assert.equal(next.outcome.text, sibling.title);
    assert.notEqual(third.title, receipt.title);
    assert.deepEqual(next.bodies[1], totals(third.spent));
    return {
      first: first.outcome,
      again: again.outcome,
      sibling: next.outcome,
      receipt,
      second,
      third,
    };
  });

  const original = graph();
  const { charges, budgets } = original;
  assert.deepEqual(budgets, [[outside, 0], [left, 0], [parent, 1]]);
  assert.equal(charges.length, 9);
  assert.equal(new Set(charges.map((r) => r.id)).size, 3);
  assert.equal(new Set(charges.map((r) => r.data.job)).size, 3);
  const first = checkCharge(
    charges.slice(0, 3),
    left,
    runs.first.source,
    runs.receipt,
  );
  const second = checkCharge(
    charges.slice(3, 6),
    left,
    runs.again.source,
    runs.second,
  );
  const third = checkCharge(
    charges.slice(6),
    right,
    runs.sibling.source,
    runs.third,
  );
  assert.deepEqual(
    original.usage,
    [first, second, third].map((amount, i) => {
      const measurement = charges[3 * i + 1];
      return {
        version: measurement.version,
        data: {
          scope: measurement.data.scope,
          amount,
          unit,
          action: "@assistant--read--budgeted_title",
          operation: measurement.id,
        },
      };
    }),
  );
  const expected = {
    parent: totals(first + second + third, 1),
    left: totals(first + second, 0),
    sibling: totals(third),
  };

  await withRoom(async ({ a, b }) => {
    const chat = room(a, left);
    const before = traces();
    assert.deepEqual(await post(chat, "first", steps), runs.first);
    assert.deepEqual(traces(), before, "Desktop retry started another turn");
    assert.equal((await chat.readMessages()).length, 4);
    // Compare live reads with the independently projected settled usage.
    const after = async (chat: Chat, key: string) =>
      (await invoke(chat, key, [read])).bodies[0];
    assert.deepEqual(await after(chat, "leaf-restart"), expected.left);
    assert.deepEqual(
      await after(room(b, right), "sibling-restart"),
      expected.sibling,
    );
    assert.deepEqual(
      await after(room(a, parent), "parent-restart"),
      expected.parent,
    );
  });
  assert.deepEqual(graph(), original);
  console.log(JSON.stringify({
    receipts: [runs.receipt, runs.second, runs.third],
    budgetsAfterRestart: expected,
    measuredUsage: original.usage.map((row) => row.data.amount),
    states: charges.map((row) => row.data.state),
    calls: traces().map((t) => ({
      titleListed: t.titleListed,
      statuses: t.results.map((r) => r.status_code),
    })),
    replayedDesktopPost: true,
  }));
}

try {
  await run(wasm);
} finally {
  Deno.removeSync(root, { recursive: true });
}
