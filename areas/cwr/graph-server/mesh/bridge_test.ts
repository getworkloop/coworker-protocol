import { RoomViews } from "./views_fixture.ts";
import assert from "node:assert/strict";
import { Buffer } from "node:buffer";
import { openBridge } from "./bridge.ts";
const bel = (n: number) => ({
  value: String(n),
  assetCode: "BEL",
  assetScale: 0,
});
const principal = "cwp://test/buyer",
  resource = "cwp://test/gpu",
  target = "ramses-gpu",
  tool = "local-inference/chat_completions";
const caller = "buyer@example.test";
const policy = {
  principal,
  resource,
  target,
  tool,
  caller,
  perCall: 100,
  budget: 150,
};
const quote = (id: string, n: number) => ({
  id,
  caller,
  target,
  tool,
  tariffId: "price",
  tariffVersion: 1,
  scheme: "exact",
  assetCode: "BEL",
  assetScale: 0,
  status: "open",
  debitAmount: bel(n),
  holdAmount: bel(n),
  maxDebitAmount: bel(n),
  expiresAt: new Date(Date.now() + 600000).toISOString(),
});
const buy = {
  op: "reserve",
  requestId: "first",
  principal,
  resource,
  target,
  tool,
  quote: quote("a", 100),
  args: { model: "synthetic" },
};
const read = { op: "read", principal, requestId: "first" };
const receipt = (n: number) =>
  Buffer.from(
    JSON.stringify({
      method: "arbitrum-bel",
      mode: "off_us_eip3009",
      reference: "tx1",
      status: "success",
      timestamp: new Date().toISOString(),
      fundingCurrency: "BEL",
      amount: bel(n),
    }),
  ).toString("base64url");
const settle = {
  op: "settle",
  requestId: "first",
  quoteId: "a",
  reference: "tx1",
  receipt: receipt(100),
};
Deno.test("CWR gates resource and maximum debit independently of Mesh settlement and receipt access", async () => {
  const dir = await Deno.makeTempDir();
  const grants = (...permissions: string[]) =>
    Deno.writeTextFileSync(
      dir + "/policy.json",
      JSON.stringify({ ...policy, permissions }),
    );
  let bridge = await openBridge(dir);
  const call = (req: unknown) => bridge.run(req) as Record<string, unknown>;
  const deny = (req: unknown) => assert.throws(() => call(req));
  try {
    grants("receipt");
    deny(buy);
    deny(settle);
    grants("purchase", "receipt");
    deny({ ...buy, principal: "unrelated" });
    deny({ ...buy, resource: "different" });
    deny({
      ...buy,
      target: "elsewhere",
      quote: { ...buy.quote, target: "elsewhere" },
    });
    deny({ ...buy, quote: { ...buy.quote, caller: "somebody-else" } });
    deny({
      ...buy,
      quote: { ...buy.quote, expiresAt: "2000-01-01T00:00:00Z" },
    });
    deny({
      ...buy,
      quote: { ...buy.quote, maxDebitAmount: { ...bel(100), assetScale: 6 } },
    });
    deny({ ...buy, quote: { ...buy.quote, holdAmount: bel(1.5) } });
    deny({ ...buy, quote: quote("high", 101) });
    deny({
      ...buy,
      quote: { ...buy.quote, scheme: "upto", maxDebitAmount: bel(101) },
    });
    assert.equal(call(buy).pay, true);
    assert.equal(call(buy).pay, false);
    deny({ ...buy, args: { model: "different" } });
    deny({ ...buy, requestId: "again" });
    const second = { ...buy, requestId: "second", quote: quote("b", 51) };
    deny(second);
    bridge.close();
    bridge = await openBridge(dir);
    assert.equal(call(read).state, "pending");
    assert.equal(call(buy).pay, false);
    deny({ ...settle, reference: "different" });
    deny({ ...settle, receipt: receipt(101) });
    deny({ ...settle, quoteId: "b" });
    grants();
    assert.equal(call(settle).state, "settled");
    assert.equal(call(settle).state, "settled");
    deny(read);
    bridge.close();
    bridge = await openBridge(dir);
    grants("receipt");
    assert.equal(call(read).receipt, settle.receipt);
    const views = new RoomViews();
    const controller = new AbortController();
    const session = bridge.receiptView(
      {
        principal,
        graph: "cwp://test",
        device: "test-device",
        signal: controller.signal,
        current: () => true,
      },
      resource,
      "first",
    );
    const page = await views.open(session);
    assert.deepEqual(page.controls, [["heading", "Payment"], [
      "badge",
      "settled",
    ], ["text", "tx1"]]);
    await assert.rejects(
      views.invoke(session, {
        action: "purchase",
        requestId: "second",
        version: page.version,
        value: "",
      }),
    );
    const live = views.subscribe(session, "watch", page.version);
    grants("purchase");
    views.committed(session.graph);
    await assert.rejects(live);
    views.close();
    deny({ ...read, principal: "other" });
    deny(second);
    grants("purchase");
    deny(read);
    deny(second);
    const last = { ...second, quote: quote("b", 50) };
    assert.equal(call(last).pay, true);
    deny({
      ...settle,
      requestId: "second",
      quoteId: "b",
      receipt: receipt(50),
    });
  } finally {
    bridge.close();
    await Deno.remove(dir, { recursive: true });
  }
});

Deno.test("issuer tab exposure, multiple calls, verified clearing and replay", async () => {
  const dir = await Deno.makeTempDir();
  const mode = "off_us_issuer_tab", tabId = "tab-A";
  const setGrants = (permissions: string[]) =>
    Deno.writeTextFileSync(
      dir + "/policy.json",
      JSON.stringify({ ...policy, mode, permissions, budget: 200 }),
    );
  setGrants(["purchase", "receipt"]);
  let bridge = await openBridge(dir);
  const call = (r: unknown) => bridge.run(r) as Record<string, unknown>;
  const deny = (r: unknown) => assert.throws(() => call(r));
  const write = { ...buy, tabId };
  const header = (timestamp: string, reference = tabId) =>
    Buffer.from(JSON.stringify({
      method: "arbitrum-bel",
      mode,
      reference,
      status: "success",
      timestamp,
      fundingCurrency: "BEL",
      amount: bel(100),
    })).toString("base64url");
  const first = {
    ...settle,
    reference: tabId,
    receipt: header("2026-12-30T12:00:01Z"),
  };
  const second = {
    ...first,
    requestId: "second",
    quoteId: "b",
    receipt: header("2026-12-30T12:00:02Z"),
  };
  const clear = {
    op: "clear",
    tabId,
    reference: "clearing-1",
    paidBels: 200,
    requestIds: ["first", "second"],
  };
  try {
    assert.equal(call(write).pay, true);
    deny({ ...write, tabId: "other" });
    deny(settle);
    deny({
      ...first,
      receipt: header("2026-12-30T12:00:00Z", "other"),
      reference: "other",
    });
    assert.equal(call(first).state, "outstanding");
    assert.equal(call(first).state, "outstanding");
    assert.equal(call(read).clearingReference, null);
    assert.equal(call(read).outstandingBels, 100);
    assert.equal(
      call({ ...write, requestId: "second", quote: quote("b", 100) }).pay,
      true,
    );
    deny({ ...clear, paidBels: 100, requestIds: ["first"] });
    deny({ ...second, receipt: first.receipt });
    const original = JSON.parse(
      Buffer.from(first.receipt, "base64url").toString(),
    );
    const reordered = Object.fromEntries(Object.entries(original).reverse());
    deny({
      ...second,
      receipt: Buffer.from(JSON.stringify(reordered)).toString("base64url"),
    });
    assert.equal(call(second).state, "outstanding");
    const third = {
      ...write,
      requestId: "third",
      quote: quote("c", 1),
      tabId: "tab-B",
    };
    deny(third);
    deny({ ...clear, tabId: "other" });
    deny({ ...clear, reference: tabId });
    deny({ ...clear, paidBels: 100 });
    deny({ ...clear, requestIds: ["second", "second"] });
    deny({ ...clear, requestIds: ["first"] });
    assert.equal(call(read).state, "outstanding");
    setGrants([]);
    assert.equal(call(clear).state, "cleared");
    assert.equal(
      call({ ...clear, requestIds: ["second", "first"] }).state,
      "cleared",
    );
    deny({ ...clear, reference: "changed" });
    deny(read);
    bridge.close();
    bridge = await openBridge(dir);
    setGrants(["purchase", "receipt"]);
    assert.equal(call(first).state, "cleared");
    assert.equal(call(read).receipt, first.receipt);
    assert.equal(call(read).tabId, tabId);
    assert.equal(call(read).clearingReference, clear.reference);
    assert.equal(call(read).outstandingBels, 0);
    assert.equal(
      call({ ...read, requestId: "second" }).receipt,
      second.receipt,
    );
    deny(third);
  } finally {
    bridge.close();
    await Deno.remove(dir, { recursive: true });
  }
});
