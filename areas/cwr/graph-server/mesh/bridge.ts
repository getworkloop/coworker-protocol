// Local trusted host API only. No wallet or payment credentials enter this
// adapter. Authenticate the caller, verify the quote and reconcile settlement
// evidence in the host before calling the corresponding operation.
import { DatabaseSync } from "node:sqlite";
import { createHash } from "node:crypto";
import { Buffer } from "node:buffer";
import { join } from "node:path";
import type { ViewSession } from "./views_fixture.ts";
import { loadPolicy } from "./policy.ts";

function requireThat(test: unknown, reason: string): asserts test {
  if (!test) throw new Error(reason);
}
function object(x: unknown) {
  requireThat(
    x && typeof x === "object" && !Array.isArray(x),
    "invalid object",
  );
  return x as Record<string, unknown>;
}
function field(x: unknown) {
  requireThat(
    typeof x === "string" && x.length <= 1024 && x.trim() !== "" &&
      !x.includes("\0"),
    "invalid field",
  );
  return x;
}
function limit(x: unknown) {
  requireThat(
    typeof x === "number" && Number.isSafeInteger(x) && x >= 0 &&
      x <= 100_000_000,
    "invalid BEL limit",
  );
  return x;
}
function asset(a: Record<string, unknown>) {
  requireThat(a.assetCode === "BEL" && a.assetScale === 0, "invalid BEL asset");
}
function amount(x: unknown) {
  const a = object(x);
  asset(a);
  const value = field(a.value);
  requireThat(/^(0|[1-9][0-9]*)$/.test(value), "invalid amount");
  return limit(Number(value));
}
function digest(x: unknown) {
  return createHash("sha256").update(JSON.stringify(x)).digest("hex");
}

export async function openBridge(dir: string) {
  const stat = Deno.lstatSync(dir);
  requireThat(
    stat.isDirectory && stat.uid === Deno.uid() && !(stat.mode! & 0o077),
    "private directory required",
  );
  const vm = await loadPolicy();
  const db = new DatabaseSync(join(dir, "purchases.sqlite"));
  db.exec(`PRAGMA busy_timeout=30000;
 CREATE TABLE IF NOT EXISTS purchases(
   id TEXT PRIMARY KEY,principal TEXT NOT NULL, resource TEXT NOT NULL,
   target TEXT NOT NULL,tool TEXT NOT NULL,quote_id TEXT NOT NULL UNIQUE,
   fingerprint TEXT NOT NULL,maximum INTEGER NOT NULL,scheme TEXT NOT NULL,
   paid INTEGER,reference TEXT UNIQUE,receipt TEXT);
 CREATE TABLE IF NOT EXISTS tab_calls(
   request_id TEXT PRIMARY KEY REFERENCES purchases(id), expected_tab TEXT,tab_id TEXT,
   receipt_digest TEXT UNIQUE);
 CREATE TABLE IF NOT EXISTS clearings(
   tab_id TEXT PRIMARY KEY,reference TEXT NOT NULL UNIQUE,paid INTEGER NOT NULL);`);
  function cleared(tabId: string) {
    return db.prepare("SELECT * FROM clearings WHERE tab_id=?").get(tabId);
  }
  // The observer verifies the actual TabSettled log and parties before this
  // local reconciliation. One transaction can cover several original calls.
  function clear(req: Record<string, unknown>) {
    const tabId = field(req.tabId),
      reference = field(req.reference),
      paid = limit(req.paidBels);
    requireThat(
      tabId !== reference && paid > 0 && Array.isArray(req.requestIds),
      "invalid clearing",
    );
    const expected = req.requestIds.map(field).sort();
    const calls = db.prepare(
      `SELECT p.id,p.paid FROM tab_calls t JOIN purchases p ON p.id=t.request_id
     WHERE t.tab_id=? OR (t.tab_id IS NULL AND t.expected_tab=?)`,
    ).all(tabId, tabId);
    requireThat(
      calls.length > 0 && calls.every((c) => c.paid !== null) &&
        JSON.stringify(calls.map((c) => String(c.id)).sort()) ===
          JSON.stringify(expected) &&
        calls.reduce((n, c) => n + Number(c.paid), 0) === paid,
      "unmatched clearing",
    );
    const prior = cleared(tabId);
    if (prior) {
      requireThat(
        prior.reference === reference && prior.paid === paid,
        "conflicting clearing",
      );
    } else {
      requireThat(
        !db.prepare("SELECT 1 FROM purchases WHERE reference=?").get(reference),
        "already recorded",
      );
      db.prepare("INSERT INTO clearings VALUES(?,?,?)").run(
        tabId,
        reference,
        paid,
      );
    }
    return { ok: true, state: "cleared", tabId, clearingReference: reference };
  }
  function transact(input: unknown) {
    const req = object(input);
    if (req.op === "clear") return clear(req);
    const id = field(req.requestId);
    const prior = db.prepare("SELECT * FROM purchases WHERE id=?").get(id);
    const tab = db.prepare("SELECT * FROM tab_calls WHERE request_id=?").get(
      id,
    );
    // A trusted settlement observer can reconcile after grant loss. This
    // operation never confers read access or returns the stored receipt.
    if (req.op === "settle") {
      requireThat(
        prior && prior.quote_id === field(req.quoteId),
        "reservation required",
      );
      const header = field(req.receipt);
      requireThat(
        /^[A-Za-z0-9_-]+={0,2}$/.test(header),
        "invalid receipt encoding",
      );
      const payload = object(
        JSON.parse(Buffer.from(header, "base64url").toString("utf8")),
      );
      const paid = amount(payload.amount);
      const reference = field(req.reference);
      requireThat(
        payload.method === "arbitrum-bel" &&
          payload.mode === (tab ? "off_us_issuer_tab" : "off_us_eip3009") &&
          payload.status === "success" && payload.reference === reference &&
          payload.fundingCurrency === "BEL" &&
          Number.isFinite(Date.parse(field(payload.timestamp))),
        "unmatched settlement",
      );
      requireThat(
        paid <= Number(prior.maximum) &&
          (prior.scheme !== "exact" || paid === prior.maximum),
        "unmatched payment",
      );
      if (tab) {
        requireThat(
          (!tab.expected_tab || tab.expected_tab === reference) &&
            (req.tabId === undefined || req.tabId === reference),
          "wrong tab",
        );
      }
      if (prior.receipt) {
        requireThat(prior.receipt === header, "conflicting receipt");
      } else {
        if (tab) {
          requireThat(!cleared(reference), "tab already cleared");
          db.prepare(
            "UPDATE tab_calls SET tab_id=?,receipt_digest=? WHERE request_id=?",
          )
            .run(reference, digest([reference, payload.timestamp, paid]), id);
        } else {
          requireThat(
            !db.prepare("SELECT 1 FROM clearings WHERE reference=?").get(
              reference,
            ),
            "already cleared",
          );
        }
        db.prepare(
          "UPDATE purchases SET receipt=?,reference=?,paid=? WHERE id=?",
        ).run(header, tab ? null : reference, paid, id);
      }
      return {
        ok: true,
        requestId: id,
        state: tab
          ? (cleared(reference) ? "cleared" : "outstanding")
          : "settled",
      };
    }
    requireThat(req.op === "reserve" || req.op === "read", "unknown operation");
    const principal = field(req.principal);
    const p = object(
      JSON.parse(Deno.readTextFileSync(join(dir, "policy.json"))),
    );
    requireThat(
      Array.isArray(p.permissions) &&
        p.permissions.every((x) => typeof x === "string"),
      "invalid policy",
    );
    const policy = [
      field(p.principal),
      field(p.resource),
      field(p.target),
      field(p.tool),
      p.permissions,
      limit(p.perCall),
      limit(p.budget),
    ];
    const scope = req.op === "read" ? prior : req;
    requireThat(
      scope && (!prior || prior.principal === principal),
      "access denied",
    );
    const resource = field(scope.resource),
      target = field(scope.target),
      tool = field(scope.tool);
    function check(cost: number[], totals: number[]) {
      const [result] = vm.evalList(
        "authorize",
        principal,
        resource,
        target,
        tool,
        String(req.op),
        JSON.stringify(policy),
        JSON.stringify(cost),
        JSON.stringify(totals),
      );
      requireThat(result === "allow", "access denied");
    }
    if (req.op === "read") {
      requireThat(prior, "access denied");
      if (req.resource !== undefined) {
        requireThat(req.resource === resource, "wrong view");
      }
      check([0, 0, 0], [0, 0]);
      const clearing = tab?.tab_id ? cleared(String(tab.tab_id)) : undefined;
      return {
        ok: true,
        requestId: id,
        state: !prior.receipt
          ? "pending"
          : tab
          ? (clearing ? "cleared" : "outstanding")
          : "settled",
        tabId: tab?.tab_id ?? null,
        clearingReference: clearing?.reference ?? null,
        outstandingBels: tab?.tab_id && !clearing ? prior.paid : 0,
        quoteId: prior.quote_id,
        reference: tab?.tab_id ?? prior.reference,
        receipt: prior.receipt,
      };
    }
    const quote = object(req.quote);
    const quoteId = field(quote.id);
    const caller = field(p.caller);
    requireThat(
      quote.caller === caller && quote.target === target &&
        quote.tool === tool && quote.status === "open",
      "quote scope mismatch",
    );
    asset(quote);
    const maximum = amount(quote.maxDebitAmount),
      hold = amount(quote.holdAmount),
      estimate = amount(quote.debitAmount);
    const scheme = quote.scheme;
    requireThat(
      maximum > 0 &&
        (scheme === "upto" ||
          (scheme === "exact" && estimate === maximum && hold === maximum)),
      "invalid quote bounds",
    );
    const mode = p.mode ?? "off_us_eip3009";
    requireThat(
      mode === "off_us_issuer_tab" || mode === "off_us_eip3009",
      "unsupported mode",
    );
    const expectedTab = req.tabId === undefined ? null : field(req.tabId);
    requireThat(!expectedTab || mode === "off_us_issuer_tab", "wrong mode");
    if (prior) {
      requireThat(
        Boolean(tab) === (mode === "off_us_issuer_tab") &&
          (tab?.expected_tab ?? null) === expectedTab,
        "changed reservation mode",
      );
    }
    const fingerprint = digest([
      principal,
      resource,
      target,
      tool,
      quote,
      object(req.args),
    ]);
    if (prior) {
      requireThat(prior.fingerprint === fingerprint, "conflicting retry");
    }
    const totals = db.prepare(
      `SELECT COALESCE(SUM(paid),0) spent,COALESCE(SUM(CASE WHEN receipt IS NULL THEN maximum ELSE 0 END),0) held FROM purchases WHERE id<>?`,
    ).get(id)!;
    check([maximum, hold, estimate], [limit(totals.spent), limit(totals.held)]);
    if (!prior) {
      requireThat(
        Date.parse(field(quote.expiresAt)) > Date.now(),
        "expired quote",
      );
      db.prepare(
        "INSERT INTO purchases(id,principal,resource,target,tool,quote_id,fingerprint,maximum,scheme) VALUES(?,?,?,?,?,?,?,?,?)",
      )
        .run(
          id,
          principal,
          resource,
          target,
          tool,
          quoteId,
          fingerprint,
          maximum,
          scheme,
        );
      if (mode === "off_us_issuer_tab") {
        requireThat(
          !expectedTab || !cleared(expectedTab),
          "tab already closed",
        );
        db.prepare("INSERT INTO tab_calls(request_id,expected_tab) VALUES(?,?)")
          .run(id, expectedTab);
      }
    }
    return { ok: true, pay: !prior, requestId: id, quoteId, maximum };
  }
  return {
    run(input: unknown) {
      db.exec("BEGIN IMMEDIATE");
      try {
        const result = transact(input);
        db.exec("COMMIT");
        return result;
      } catch (error) {
        db.exec("ROLLBACK");
        throw error;
      }
    },
    // The embedding Graph Server supplies the authenticated session. A
    // receipt view can never start or confirm a purchase.
    receiptView(
      session: Omit<ViewSession, "transact">,
      resource: string,
      requestId: string,
    ): ViewSession {
      requireThat(
        resource === session.graph || resource.startsWith(session.graph + "/"),
        "wrong graph",
      );
      const { principal } = session;
      const run = this.run;
      return {
        ...session,
        transact(input) {
          requireThat(input === undefined, "read only");
          const result = run({
            op: "read",
            principal,
            resource,
            requestId,
          });
          requireThat("receipt" in result, "read denied");
          return Promise.resolve({
            version: digest([
              resource,
              requestId,
              field(result.state),
              result.reference,
              result.clearingReference,
            ]),
            controls: vm.evalList(
              "receipt-controls",
              field(result.state),
              String(result.reference ?? ""),
              String(result.clearingReference ?? ""),
            ) as string[][],
          });
        },
      };
    },
    close() {
      db.close();
      vm.close();
    },
  };
}

if (import.meta.main) {
  try {
    const request = await new Response(Deno.stdin.readable).json();
    const bridge = await openBridge(Deno.args[0]);
    try {
      console.log(JSON.stringify(bridge.run(request)));
    } finally {
      bridge.close();
    }
  } catch {
    console.log(JSON.stringify({ ok: false, error: "purchase declined" }));
  }
}
