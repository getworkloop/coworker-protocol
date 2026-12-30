"""Offline interoperability probe for the reviewed 2026-12-30 reference files."""
import ast
import base64
from concurrent.futures import ThreadPoolExecutor
from datetime import UTC, datetime, timedelta
from hashlib import sha256
import json
from pathlib import Path
import subprocess
import sys

from tempfile import TemporaryDirectory
from types import SimpleNamespace
from typing import Any
from zipfile import ZipFile

if not __debug__:
    raise RuntimeError("Assertions must be enabled")

root = Path(__file__).resolve().parent
with ZipFile(sys.argv[1]) as archive:
    def reference(name, digest):
        data = archive.read("mesh-interop-dev-kit/" + name)
        if sha256(data).hexdigest() != digest:
            raise ValueError("Review the new reference before running this test")
        return data.decode()

    config = reference("modules/bel-settlement/src/bel_settlement/config.py", "8c03459a1649ba95d8d32ec228dc196bb5784066be4a2283f09d36a075fce38e")
    guard = reference("modules/bel-settlement/src/bel_settlement/guard.py", "e899337c3fead7885bf436f37a6bf943d8d1b8f4a4feee2e7b61fcbff541dd45")
    spec = reference("specs/03-bel-token-and-pricing.md", "dde5f6519c2a7e4fed108dbd62d839b6302ac1ea3f9ae7f6379bb65300aa9e02")

# Isolate only these four reviewed serialization functions. No module imports,
# relayer, external clients, wallet, contract or signing keys are needed.
ns = dict(base64=base64, json=json, datetime=datetime, UTC=UTC, Any=Any,
          BEL_ASSET_CODE="BEL", BEL_ASSET_SCALE=0)
for source, names in [(config, ("parse_whole_bels", "open_payments_bel_amount")),
                      (guard, ("_b64url_encode_json", "payment_receipt_header"))]:
    for name in names:
        fn, = [n for n in ast.walk(ast.parse(source))
               if isinstance(n, ast.FunctionDef) and n.name == name]
        exec(compile(ast.Module(body=[fn], type_ignores=[]), name, "exec"), ns)

quote = json.loads(spec.split("### 2.3 ")[1].split("```json")[1].split("```")[0])
quote["expiresAt"] = (datetime.now(UTC) + timedelta(minutes=5)).isoformat()
policy = dict(principal="cwp://test/client", resource="cwp://test/inference",
              target=quote["target"], tool=quote["tool"], caller=quote["caller"],
              permissions=["purchase", "receipt"], perCall=100, budget=100)
req = {key: policy[key] for key in ("principal", "resource", "target", "tool")}
req.update(op="reserve", requestId="purchase-1", quote=quote, args={"model": "offline"})
reference = "0x" + "01" * 32
header = ns["payment_receipt_header"](SimpleNamespace(
    mode="off_us_eip3009", tx_hash=reference, paid_bels=100))

with TemporaryDirectory() as directory:
    path = Path(directory, "policy.json")
    path.write_text(json.dumps(policy))

    def call(data):
        run = subprocess.run(["deno", "run", "--cached-only", "--node-modules-dir=none",
                              "--allow-sys=uid", "--allow-env=RBEL_WASM", "--allow-read",
                              "--allow-write=" + directory, str(root / "bridge.ts"), directory],
                             input=json.dumps(data), capture_output=True, text=True, check=True)
        return json.loads(run.stdout)

    assert not call(req)["ok"]  # Original maximum 20,000 exceeds the local cap.
    price = ns["open_payments_bel_amount"](100)
    quote.update(id="qt_test", scheme="exact", pricingModel="fixed",
                 holdAmount=price, maxDebitAmount=price, debitAmount=price, receiveAmount=price)
    with ThreadPoolExecutor(max_workers=2) as pool:
        results = list(pool.map(call, [req, req]))
    assert sorted(r["pay"] for r in results) == [False, True], results
    read = dict(op="read", principal=policy["principal"], requestId=req["requestId"])
    assert call(read)["state"] == "pending"
    assert call(dict(op="settle", requestId=req["requestId"], quoteId=quote["id"],
                     receipt=header, reference=reference))["state"] == "settled"
    assert call(read)["receipt"] == header
    policy["permissions"] = ["purchase"]
    path.write_text(json.dumps(policy))
    assert not call(read)["ok"]
    print("Reference maximum denied, concurrent retry admitted once, original guard header recovered after restart, revoked read denied")

# The original tab header names the tab, not the later clearing transaction.
with TemporaryDirectory() as directory:
    policy.update(mode="off_us_issuer_tab", permissions=["purchase", "receipt"])
    Path(directory, "policy.json").write_text(json.dumps(policy))
    tab = "0x" + "02" * 32
    req["tabId"] = tab
    assert call(req)["pay"]
    header = ns["payment_receipt_header"](SimpleNamespace(
        mode=policy["mode"], tx_hash=None, tab_id=tab, paid_bels=100))
    accept = dict(op="settle", requestId=req["requestId"], quoteId=quote["id"],
                  receipt=header, reference=tab)
    assert call(accept)["state"] == "outstanding"
    assert call(accept)["state"] == "outstanding"
    pending = call(read)
    assert pending["receipt"] == header and pending["outstandingBels"] == 100
    assert pending["tabId"] == tab and pending["clearingReference"] is None
    clear = dict(op="clear", tabId=tab, paidBels=100,
                 requestIds=[req["requestId"]], reference=reference)
    assert not call({**clear, "paidBels": 101})["ok"]
    assert call(clear)["state"] == "cleared"
    assert call(clear)["state"] == "cleared"
    assert not call({**clear, "reference": "different"})["ok"]
    closed = call(read)
    assert closed["receipt"] == header and closed["tabId"] == tab
    assert closed["clearingReference"] == reference and closed["outstandingBels"] == 0
    print("Original tab header preserved across restart and synthetic clearing, duplicate and conflicting evidence checked")
