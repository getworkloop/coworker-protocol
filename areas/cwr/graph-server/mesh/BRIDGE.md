# CWR boundary for José's Mesh

This is a local host library and a one-request stdin adapter for the inference
purchase harness. There is no listener or new Mesh endpoint. The only wire
objects consumed here are the original Spec 03 Quote and the unmodified
`Payment-Receipt` from `SettlementDecision.payment_receipt_header()`. Local
operation names, request IDs and clearing evidence never enter the Mesh headers.

## Authority and custody

Use a separate private directory for one operator, budget and Mesh deployment.
The operator owns `policy.json`. The embedding service authenticates the person
and device, derives the principal from a current session, verifies the Mesh
quote and pins its caller, destination, tool, request arguments and tariff.
Never proxy stdin or `run()` from an untrusted client. Only the trusted payment
observer may submit settle or clear. This prototype has no public key directory,
production credential, relayer, RPC connection or live payment function. It
cannot verify the quote signature or finality from a receipt header alone.

An example synthetic `policy.json` for Workloop as issuer follows. The local
principal is distinct from the Mesh caller and the bonded tab signer.

```json
{
  "principal": "cwp://test/buyer",
  "resource": "cwp://test/gpu",
  "target": "ramses-gpu",
  "tool": "local-inference/chat_completions",
  "caller": "buyer@example.test",
  "mode": "off_us_issuer_tab",
  "permissions": ["purchase", "receipt"],
  "perCall": 100,
  "budget": 150
}
```

Use the same CWP checkout and embedded RBel build as Graph Server. From the
repository root, with Rust and wasm32-wasip1 available, run

```sh
private=$(mktemp -d)
export RBEL_WASM="$private/mesh.wasm"
sh areas/rbel/integrations/typescript/build-wasm.sh
cd areas/cwr/graph-server/mesh
deno test -A bridge_test.ts
python3 -I reference_test.py /path/to/bells-governance-references.zip
```

The Python probe checks the three reviewed file hashes and loads only four
serialization functions from the supplied sources. Its quote and clearing
examples are synthetic. It exercises two concurrent processes and a fresh
process for each read. It does not sign, broadcast or confirm transactions.

## Embedding

Import `openBridge(dir)`, use `run(input)` and call `close()` at shutdown.
Alternatively, run `deno run -A bridge.ts "$dir"` once per input JSON object.
The CLI returns JSON on stdout. Check `ok`, not only the process status. The
library throws on denial. Fail closed on a timeout, invalid output or an
unrecognized response.

1. **Before signing**, supply `op: "reserve"`, the authenticated `principal`,
   `resource`, `target`, `tool`, a stable `requestId`, the original verified
   `quote` and `args`. For issuer tabs supply the intended `tabId` when known to
   pin it before signing. If omitted, the observer binds it at acceptance. The
   [RBel pack](policy.rbel.md) opens a CWR session, checks resource visibility
   and the purchase grant, then checks the maximum against both caps. Costs use
   whole BEL and assetScale 0. Open exposure uses the maximum debit, even when
   an estimate or hold is smaller. Only `ok: true, pay: true` admits a new
   attempt. Use the same arguments and quote and never exceed the approved
   maximum. An exact retry has `pay: false`. A reused quote or changed input is
   rejected. Do not automatically repay an uncertain attempt.
2. **After merchant acceptance**, the trusted observer supplies `op: "settle"`,
   `requestId`, `quoteId`, `receipt` (the original header string) and
   `reference`. For `off_us_issuer_tab`, the reference is the guard's tab ID.
   The purchase is **outstanding**. Only the amount incurred counts against the
   remaining budget. For `off_us_eip3009` (the default when mode is omitted),
   use the independently verified transaction hash as reference. That purchase
   is **settled**. The two modes cannot substitute for one another.
3. **After separate tab clearing**, verify the successful receipt, expected
   chain, BelVouch emitter, TabSettled event, tab ID, issuer, merchant, acquirer
   and amount against independent settlement evidence. Convert the contract
   amount to whole BEL exactly. Then submit `op: "clear"`, `tabId`, `reference`
   (the clearing transaction hash), `paidBels` (integer) and `requestIds` (all
   local calls on this tab). Use one deployment and a dedicated tab with no
   out-of-band calls. Mismatched totals, partial sets, conflicting evidence and
   reuse of a clearing transaction fail. Exact retries are harmless. Clearing
   ends outstanding exposure and preserves the incurred cost. The original tab
   receipt stays intact.
4. **To retrieve evidence**, submit `op: "read"`, `principal` and `requestId`.
   Current resource and receipt permission are required. The response includes
   `state`, `receipt`, `reference`, `tabId`, `clearingReference` and
   `outstandingBels`. A pending reservation has no receipt. Revoking purchase
   permission can leave receipt access intact. Revoking receipt access cannot
   prevent the host from recording a completed payment. A paid request does not
   grant access to inference output.
5. For the existing generic BFDS renderer, use
   `server.views.open(bridge.receiptView(session, resource, requestId))` with a
   verified Graph Server binding. The same binding supports subscription and
   cancellation. The host can call `server.views.committed(session.graph)` after
   a commit for immediate refresh. Otherwise the next long poll rechecks state.
   The projection is read-only and excludes the raw header.

The local SQLite journal stores reservations, request fingerprints, original
receipts and clearing references. It contains no prompt bodies or signing keys.
It is separate from the team transcript and is never a source of funds or Mesh
ledger balances. Preserve it on restart. A crash before receipt recording keeps
the reservation charged at its maximum until reconciled. There is no automatic
expiry release, refund, distributed lock or tab slashing flow. Quote canonical
signature bytes and live deployment validation require the purchase host.
The view session and subscription tests use a local copy of the room view fixture. No running Graph Server is exercised.
