"""Offline acceptance test. All participants are synthetic, all HTTP stays in ASGI."""

import base64
import json
import os
import secrets
import subprocess
import sys
import time
from datetime import UTC, datetime
from pathlib import Path

from bel_settlement.config import open_payments_bel_amount as money
from cryptography.exceptions import InvalidSignature
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey
from eth_account import Account
from eth_tester.exceptions import TransactionFailed
from fastapi.testclient import TestClient

from appliance import (
    ARGS,
    CALLER,
    DIRECT,
    TAB,
    TARGET,
    TOOL,
    Appliance,
    canonical,
    decode,
    load_model,
)
from local_chain import LocalChain
from mesh.hub_jwt import verify_ed25519_canonical_json
from bel_settlement.eip3009 import sign_settlement_authorization, sign_tab_claim

if not __debug__:
    raise RuntimeError("Acceptance checks require enabled assertions")


def graph(folder, **request):
    return json.loads(
        subprocess.check_output(
            [
                "deno",
                "run",
                "--cached-only",
                "--node-modules-dir=none",
                "--allow-sys=uid",
                "--allow-env=RBEL_WASM",
                "--allow-read",
                "--allow-write=" + str(folder),
                os.environ["BRIDGE"],
                str(folder),
            ],
            input=canonical(request),
        )
    )


QUOTE_ROUTE = "/m/workloop/v1/quotes"
SIGNED_FIELDS = (
    "id caller target tool tariffId tariffVersion pricingModel scheme debitAmount "
    "maxDebitAmount holdAmount receiveAmount feeAmount createdAt expiresAt"
).split()


def verify_quote(q, pinned):
    signed = {field: q[field] for field in SIGNED_FIELDS}
    if not verify_ed25519_canonical_json(pinned[QUOTE_ROUTE], signed, q["signature"]):
        raise InvalidSignature
    assert q["ok"] is True and q["caller"] == CALLER and q["status"] == "open"
    assert (q["target"], q["tool"], q["pricingModel"], q["scheme"]) == (
        TARGET,
        TOOL,
        "fixed",
        "exact",
    )
    assert q["tariffVersion"] == 1 and q["tariffId"] == "fixture"
    assert datetime.fromisoformat(q["expiresAt"]) > datetime.now(UTC)
    assert all(
        q[field] == money(100)
        for field in ("debitAmount", "maxDebitAmount", "holdAmount")
    )


def local_login(enrolled_key, device):
    challenge = secrets.token_bytes(32)
    enrolled_key.verify(device.sign(challenge), challenge)
    return "local-test-user"


def run(model, folder, tab):
    mode = TAB if tab else DIRECT
    folder.mkdir(mode=0o700)
    payer = Account.create()
    evm = LocalChain(payer.address)
    node = Appliance(evm, model, tab, folder)
    client = TestClient(node.app)
    # Route pins come from trusted setup, never from the quote or discovery response.
    root_key = base64.urlsafe_b64encode(node.hub.public_key().public_bytes_raw()).decode()
    pinned = {"/": root_key, QUOTE_ROUTE: node.route.public_key_b64()}
    device = Ed25519PrivateKey.generate()
    enrolled = device.public_key()
    try:
        local_login(enrolled, Ed25519PrivateKey.generate())
        raise AssertionError("wrong human credential")
    except InvalidSignature:
        pass
    principal = local_login(enrolled, device)
    scope = {
        "principal": principal,
        "resource": "local/compute",
        "target": TARGET,
        "tool": TOOL,
    }
    policy = dict(
        **scope,
        mode=mode,
        caller=CALLER,
        permissions=["purchase", "receipt"],
        perCall=100,
        budget=100,
    )
    (folder / "policy.json").write_bytes(canonical(policy))
    manifest = client.get("/.well-known/mesh-node.json").raise_for_status().json()
    assert (
        manifest["target"] == TARGET
        and manifest["pricing"][TOOL]["unit_price_bels"] == 100
    )
    settlement = manifest["settlement"]
    pins = {
        "chain": evm.deployment.caip2_chain,
        "chain_id": evm.eth.chain_id,
        "bel_token": evm.token.address,
        "splitter": evm.splitter.address,
        "vouch": evm.vouch.address,
        "merchant": evm.merchant,
        "acquirer": evm.acquirer,
    }
    assert all(settlement[k] == v for k, v in pins.items())
    args = {"target": TARGET, "tool": TOOL, "args": ARGS}
    q = client.post(QUOTE_ROUTE, json=args).raise_for_status().json()
    verify_quote(q, pinned)
    assert not verify_ed25519_canonical_json(
        pinned[QUOTE_ROUTE], {k: v for k, v in q.items() if k != "signature"}, q["signature"]
    )
    try:
        verify_quote(q, {QUOTE_ROUTE: pinned["/"]})
        raise AssertionError("accepted a different route issuer")
    except InvalidSignature:
        pass
    try:
        verify_quote(dict(q, target="other"), pinned)
        raise AssertionError("forged quote")
    except InvalidSignature:
        pass
    cid = "0x" + secrets.token_hex(32)
    reserve = dict(op="reserve", **scope, requestId=cid, quote=q, args=ARGS)
    if tab:
        reserve["tabId"] = cid
    assert not graph(folder, **dict(reserve, resource="local/private"))["ok"]
    result = graph(folder, **reserve)
    assert result["ok"] and result["pay"] and result["maximum"] == 100, result
    assert graph(folder, **reserve)["pay"] is False
    extra = client.post(QUOTE_ROUTE, json=args).json()
    verify_quote(extra, pinned)
    assert not graph(folder, **dict(reserve, quote=extra, requestId="extra"))["ok"]

    # Only now may the synthetic organization issue short-lived peer proofs.
    auth = json.loads(
        subprocess.check_output(
            [
                "deno",
                "run",
                "--node-modules-dir=none",
                "--cached-only",
                "--allow-env=WS_NO_BUFFER_UTIL,WS_NO_UTF_8_VALIDATE",
                "sign.ts",
                "peer" if tab else "delegated",
            ]
        )
    )
    assert (auth["root"] == auth["leaf"]) == tab
    assert not {auth["root"], auth["leaf"]} & {evm.issuer, payer.address}
    assert node.trusted_root == auth["root"]
    body = dict(**args, quote_id=q["id"], requestId=cid)

    def call(payment=None, payload=body):
        headers = {"Authorization": auth["headers"].pop(), **(payment or {})}
        return client.post("/fixture/call", json=payload, headers=headers)

    first = call()
    assert first.status_code == 402 and node.calls == 0
    challenge = first.json()["challenge"]
    assert (
        decode(first.headers["WWW-Authenticate"].split('request="')[1].split('"')[0])
        == challenge
    )
    assert all(challenge[k] == v for k, v in pins.items())
    assert challenge["call_id"] == cid and challenge["amount"] == q["debitAmount"]
    assert mode in challenge["accepted_modes"]
    now = int(time.time())
    if tab:
        issuer = Account.from_key(
            evm.w.provider.ethereum_tester.backend.account_keys[6].to_hex()
        )
        terms = dict(
            chain_id=pins["chain_id"],
            vouch_contract=pins["vouch"],
            merchant=pins["merchant"],
            acquirer=pins["acquirer"],
            tab_id=cid,
            due_at=now + 300,
        )
        claim = sign_tab_claim(issuer.key.hex(), owed_bels=100, **terms)
        payment = {"X-Bel-Issuer-Tab": claim.to_header_value()}
        digest = evm.vouch.functions.tabClaimDigest(
            bytes.fromhex(cid[2:]), claim.issuer, claim.merchant, claim.acquirer,
            claim.owed_base_units, claim.due_at,
        ).call()
        assert Account._recover_hash(
            digest, vrs=(claim.v, claim.r, claim.s)
        ) == issuer.address
        assert (
            call(payment).status_code == 403 and node.calls == 0
        )  # trusted but unbonded
        evm.bond()
        assert evm.issuer_stake_bels(issuer.address) == 200
        wrong = sign_tab_claim(issuer.key.hex(), owed_bels=99, **terms)
        assert call({"X-Bel-Issuer-Tab": wrong.to_header_value()}).status_code == 402
        assert node.guard.open_tab(cid) is None and node.calls == 0
    else:
        authorization = sign_settlement_authorization(
            payer.key.hex(),
            chain_id=pins["chain_id"],
            bel_token=pins["bel_token"],
            splitter=pins["splitter"],
            merchant=pins["merchant"],
            acquirer=pins["acquirer"],
            call_id=cid,
            amount_bels=100,
            valid_before=now + 300,
        )
        payment = {"Payment-Signature": authorization.to_header_value()}
    for alias in ("xx" + cid[2:], "0x" + "AB" * 32):
        assert call(payment, dict(body, requestId=alias)).status_code == 403
    assert (
        call(payment, dict(body, tool="denied")).status_code == 403 and node.calls == 0
    )
    response = call(payment).raise_for_status()
    answer = response.json()["choices"][0]["message"]["content"]
    assert answer.strip() and node.calls == 1
    assert call(payment).status_code == 409 and node.calls == 1
    header = response.headers["Payment-Receipt"]
    receipt = decode(header)
    assert receipt["mode"] == mode and receipt["amount"] == money(100)
    reference = receipt["reference"]
    if tab:
        assert reference == cid and not evm.tab_settled(cid)
        outstanding = node.guard.open_tab(cid)
        assert outstanding.latest_claim == claim and outstanding.recorded_bels == 100
        assert evm.eth.block_number == evm.start
    else:
        evm.reconcile(reference, cid, False)
    booked = graph(
        folder,
        op="settle",
        requestId=cid,
        quoteId=q["id"],
        receipt=header,
        reference=reference,
    )
    assert booked["state"] == ("outstanding" if tab else "settled"), booked
    read = {
        "op": "read",
        "principal": principal,
        "requestId": cid,
        "resource": scope["resource"],
    }
    assert not graph(folder, **dict(read, principal="other"))["ok"]
    if tab:
        assert graph(folder, **read)["outstandingBels"] == 100
        tx = evm.clear(claim)
        gas = evm.reconcile(tx, cid, True)
        assert node.guard.mark_tab_settled(cid)
        cleared = graph(
            folder, op="clear", tabId=cid, reference=tx, paidBels=100, requestIds=[cid]
        )
        assert cleared["state"] == "cleared", cleared
    else:
        tx = reference
        gas = evm.reconcile(tx, cid, False)
    try:
        if tab:
            evm.clear(claim)
        else:
            evm.settle_eip3009(evm.relay_key, authorization)
        raise AssertionError("on-chain replay")
    except TransactionFailed:
        pass
    assert evm.eth.block_number == evm.start + 1
    try:
        evm.reconcile(tx, "0x" + "00" * 32, tab)
        raise AssertionError("unrelated settlement")
    except ValueError:
        pass
    stored = graph(folder, **read)
    assert stored["receipt"] == header and stored["reference"] == reference
    assert stored["state"] == ("cleared" if tab else "settled")
    if tab:
        assert stored["clearingReference"] == tx
    assert graph(folder, **reserve)["pay"] is False
    # Revoking the local grant must also block reads of an already paid receipt.
    (folder / "policy.json").write_bytes(canonical(dict(policy, permissions=[])))
    assert not graph(folder, **read)["ok"]
    (folder / "policy.json").write_bytes(canonical(policy))
    assert graph(folder, **read)["receipt"] == header
    print(
        json.dumps(
            {
                "mode": mode,
                "chainDepth": int(not tab),
                "challenge": first.status_code,
                "graph": stored["state"],
                "tx": tx,
                "gas": gas,
                "answer": answer,
                "usage": response.json()["usage"],
                "replay": "denied",
                "scope": "denied",
                "budget": "denied",
                "receiptReadback": True,
                "receipt": receipt,
                "revokedRead": "denied",
                "merchantBaseUnits": 97500000 if tab else 99000000,
                "issuerBaseUnits": 1500000 if tab else 0,
                "protocolBaseUnits": 500000,
                "acquirerBaseUnits": 500000,
            }
        ),
        flush=True,
    )
    if tab:

        class NoChain:
            def __getattr__(self, name):
                raise AssertionError(f"owner call touched chain client: {name}")

        node.guard.client = NoChain()
        owner = client.post(
            "/fixture/call",
            json=dict(**args, requestId="0x" + secrets.token_hex(32)),
            headers={"Authorization": node.owner_header()},
        ).raise_for_status()
        free = decode(owner.headers["Payment-Receipt"])
        assert free["mode"] == "on_us" and free["amount"] == money(0)
        assert evm.eth.block_number == evm.start + 1 and node.calls == 2
        print(
            json.dumps(
                {
                    "mode": "on_us",
                    "paid": 0,
                    "transactions": 0,
                    "answer": owner.json()["choices"][0]["message"]["content"],
                }
            ),
            flush=True,
        )


if __name__ == "__main__":
    model = load_model(sys.argv[1])
    for tab in (True, False):
        run(model, Path(sys.argv[2]).resolve() / ("issuer" if tab else "direct"), tab)
