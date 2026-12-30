"""Local export only. No Mesh endpoints or wire formats are added."""
import base64
from datetime import datetime
import json
import os
import re

from cryptography.hazmat.primitives.ciphers.aead import AESGCM

RAILS = {
    "arbitrum-bel": {"off_us_eip3009", "off_us_issuer_tab"},
    "on-us": {"on_us"},
    "mesh-bel": {None},
}


def inspect_receipt(header: str) -> dict:
    """Check local profile, never use a receipt as settlement or access proof."""
    if not re.fullmatch(r"[a-zA-Z0-9_-]{1,16384}={0,2}", header):
        raise ValueError("invalid receipt encoding")
    body = json.loads(base64.urlsafe_b64decode(header + "=" * (-len(header) % 4)))
    if not isinstance(body, dict):
        raise ValueError("receipt object required")
    method, mode = body.get("method"), body.get("mode")
    if method not in RAILS or mode not in RAILS[method]:
        raise ValueError("unknown receipt profile")
    amount = body.get("amount")
    if not (
        body.get("status") == "success"
        and body.get("fundingCurrency") == "BEL"
        and isinstance(body.get("reference"), str) and body["reference"]
        and isinstance(amount, dict) and amount.get("assetCode") == "BEL"
        and type(amount.get("assetScale")) is int and amount["assetScale"] == 0
        and isinstance(amount.get("value"), str)
        and re.fullmatch(r"[0-9]+", amount["value"])
        and (mode != "on_us" or int(amount["value"]) == 0)
    ):
        raise ValueError("expected successful whole BEL receipt")
    if datetime.fromisoformat(body["timestamp"]).tzinfo is None:
        raise ValueError("timestamp without timezone")
    return body


def seal(key: bytes, audience: str, signer: str, certs: list[dict],
         receipt: str, call_id: str, payer: str, merchant: str) -> bytes:
    """Accept only public delegation fields, never request or payment credentials."""
    inspect_receipt(receipt)
    keys = ("issuer", "subject", "label", "audience", "chain_id", "exp", "nonce", "signature")
    if any(set(cert) != set(keys) for cert in certs):
        raise ValueError("unexpected delegation fields")
    data = {
        "audience": audience, "signer": signer, "chain": certs,
        "Payment-Receipt": receipt, "call_id": call_id,
        "payer": payer, "merchant": merchant,
    }
    nonce = os.urandom(12)
    return nonce + AESGCM(key).encrypt(nonce, json.dumps(data).encode(), context(audience, signer))


def context(audience: str, signer: str) -> bytes:
    return json.dumps(["local-mesh-export-v1", audience, signer]).encode()


def restore(key: bytes, audience: str, signer: str, sealed: bytes) -> dict:
    data = json.loads(AESGCM(key).decrypt(sealed[:12], sealed[12:], context(audience, signer)))
    inspect_receipt(data["Payment-Receipt"])
    return data
