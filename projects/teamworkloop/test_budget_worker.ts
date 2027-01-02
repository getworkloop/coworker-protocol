// Run after building rbel-log, with TEAMWORKLOOP_TITLE_WASM set to the
// absolute path of the metered title program. Use a disposable Desktop room.
import assert from "node:assert/strict";
import { DatabaseSync } from "node:sqlite";
import { startTestRoom } from "./test_room.ts";

type Pair = Awaited<ReturnType<typeof startTestRoom>>;
type Chat = Pair["a"]["conversations"][number];
type Call = { status_code: number; body: Record<string, unknown> };
type Trace = { listed: boolean; advertisedRef: boolean; results: Call[] };

const wasm = Deno.env.get("TEAMWORKLOOP_TITLE_WASM");
assert(wasm && wasm.startsWith("/") && Deno.statSync(wasm).isFile);
Deno.env.delete("TEAMWORKLOOP_TITLE_WASM");
Deno.env.delete("TEAMWORKLOOP_UUID_REFS");
Deno.env.delete("TEAMWORKLOOP_CODEX_WORKSPACE");
const root = Deno.makeTempDirSync(), folder = root + "/room";
const records = root + "/budget-actions.jsonl";
const provider = import.meta.dirname + "/test_budget_provider.ts";
const quote = (s: string) => "'" + s.replaceAll("'", "'\\''") + "'";
const ceiling = 20000, maximum = 10000;
const request = { request_id: "read", max_steps: maximum };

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

async function post(chat: Chat, key: string, inputs: object[]) {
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
  inputs: object[],
  codes: number[],
) {
  const before = traces().length;
  const outcome = await post(chat, key, inputs);
  const log = traces();
  assert.equal(log.length, before + 1, "one provider turn per Desktop request");
  const { listed, advertisedRef, results } = log[before];
  assert.deepEqual(results.map((r) => r.status_code), codes);
  assert.equal(listed, codes[0] !== 403);
  assert.equal(advertisedRef, listed);
  for (const { status_code, body } of results) {
    if (status_code !== 200) assert.deepEqual(Object.keys(body), ["error"]);
  }
  return { outcome, results };
}

function settled(call: Call, title: string, available: number) {
  const spent = Number(call.body.spent);
  assert(Number.isSafeInteger(spent) && spent > 0 && spent <= maximum);
  const receipt = {
    request_id: request.request_id,
    state: "settled",
    title,
    spent,
    released: maximum - spent,
    spendable: available - spent,
  };
  assert.deepEqual(call.body, receipt);
  return receipt;
}

// Independently project committed versions from the graph, including batches.
// Only inspect flat fields of the test's title records.
function chargeVersions() {
  const db = new DatabaseSync(folder + "/launch.sqlite", { readOnly: true });
  const charges = [];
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
          if (kind !== "title-charge") continue;
          assert(row[5], "charge must have a definition pin");
          assert.deepEqual(row[3], ["list", ["symbol", "randall"]]);
          const data: Record<string, unknown> = {};
          for (const [, key, value] of row[4].slice(1)) {
            data[key[1]] = Array.isArray(value) ? Number(value[1]) : value;
          }
          charges.push({ id: row[1][3][1], version: row[2][1], data });
        }
      }
    }
    return charges;
  } finally {
    db.close();
  }
}

function checkCharge(
  rows: ReturnType<typeof chargeVersions>,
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
    assert.equal(data.spend_grant, 2);
  }
  assert.equal(rows[0].data.spendable, receipt.spendable - receipt.released);
  assert.equal(rows[1].data.remaining, receipt.released);
  assert.equal(rows[2].data.remaining, receipt.released);
  assert.equal(rows[2].data.spendable, receipt.spendable);
}

async function run(wasm: string) {
  Deno.writeTextFileSync(records, "");
  const { parent, left, right, outside } = await withRoom(async ({ a }) => {
    const parent = (await a.createConversation("Project", 1)).ref[2];
    const left = (await a.createConversation("Design review", parent)).ref[2];
    const right = (await a.createConversation("Launch notes", parent)).ref[2];
    const other = await a.createChannel!("#outside", "other");
    const off = await invoke(other, "disabled", [request], [403]);
    assert.equal(off.outcome.text, "403");
    return { parent, left, right, outside: other.ref[2] };
  });
  assert.deepEqual(chargeVersions(), []);

  // The outsider has a ceiling of its own. Only the two nested branches
  // descend from both grants. Their shared parent limits their total spend.
  const limits = [parent, left, right, outside].map((id) => [id, ceiling]);
  Deno.writeTextFileSync(
    folder + "/title-budget.json",
    JSON.stringify({
      issuer: "randall",
      decision: "test-1",
      valid_from: 1,
      expires_at: 4102444800000,
      program_scope: parent,
      spend_scope: parent,
      limits: [[1, 100000], ...limits],
    }),
  );
  Deno.env.set("TEAMWORKLOOP_TITLE_WASM", wasm);
  const room = (peer: Pair["a"], id: number) =>
    peer.conversations.find((c) => c.ref[2] === id)!;
  if (Deno.args.includes("--baseline")) {
    // A checkout without the integration ignores the same configuration.
    await withRoom(async ({ a }) => {
      const off = await invoke(room(a, left), "first", [request], [403]);
      assert.equal(off.outcome.text, "403");
    });
    assert.deepEqual(chargeVersions(), []);
    console.log(JSON.stringify({ baseline: true, calls: traces() }));
    return;
  }
  const inputs = [
    request,
    request,
    { ...request, max_steps: maximum - 1 },
    { ...request, scope: right },
  ];
  const first = await withRoom(async ({ a }) => {
    const chat = room(a, left);
    const { outcome, results } = await invoke(chat, "first", inputs, [
      200,
      200,
      409,
      400,
    ]);
    assert.equal(outcome.text, chat.title);
    const receipt = settled(results[0], chat.title, ceiling);
    assert.deepEqual(results[1], results[0]);
    const other = await invoke(room(a, outside), "outside", [request], [403]);
    assert.equal(other.outcome.text, "403");
    return { outcome, receipt };
  });
  const original = chargeVersions();
  checkCharge(original, left, first.outcome.source, first.receipt);

  const next = await withRoom(async ({ a, b }) => {
    const chat = room(a, left);
    const before = traces();
    assert.deepEqual(await post(chat, "first", inputs), first.outcome);
    assert.deepEqual(traces(), before, "Desktop retry started another turn");
    assert.deepEqual(chargeVersions(), original);
    assert.equal((await chat.readMessages()).length, 2);

    // The grants name the assistant. The other member may invoke it in the
    // approved subtree. The same key names a new operation on a new response.
    const sibling = room(b, right);
    const { outcome, results } = await invoke(sibling, "second", [request], [
      200,
    ]);
    assert.equal(outcome.text, sibling.title);
    assert.notEqual(outcome.text, first.outcome.text);
    const receipt = settled(results[0], sibling.title, first.receipt.spendable);
    const denied = await invoke(sibling, "over", [
      { ...request, max_steps: ceiling },
    ], [200]);
    assert.deepEqual(denied.results[0].body, {
      request_id: request.request_id,
      state: "denied",
      spendable: receipt.spendable,
    });
    assert.equal(denied.outcome.text, "denied");
    return { outcome, receipt, denied: denied.outcome };
  });

  const all = chargeVersions();
  assert.deepEqual(all.slice(0, 3), original);
  checkCharge(all.slice(3, 6), right, next.outcome.source, next.receipt);
  assert.notEqual(all[0].id, all[3].id);
  assert.notEqual(all[0].data.job, all[3].data.job);
  assert.equal(all.length, 7);
  assert.equal(all[6].data.state, "denied");
  assert.equal(all[6].data.source, next.denied.source);
  assert.equal(all[6].data.spendable, next.receipt.spendable);
  assert.equal(traces().length, 5);
  console.log(JSON.stringify({
    first: first.receipt,
    sibling: next.receipt,
    states: all.map((row) => row.data.state),
    calls: traces().map((t) => ({
      listed: t.listed,
      statuses: t.results.map((r) => r.status_code),
    })),
    replayedDesktopPost: true,
    deniedSpendable: all[6].data.spendable,
  }));
}

try {
  await run(wasm);
} finally {
  Deno.removeSync(root, { recursive: true });
}
