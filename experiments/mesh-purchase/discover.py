"""Opt-in read-only discovery. No bearer, proxy credentials, redirects or POST."""

import argparse
import json
from urllib.parse import urlsplit

import httpx


def discover(origin, transport=None):
    parsed = urlsplit(origin)
    if (
        parsed.scheme != "https"
        or not parsed.hostname
        or parsed.username is not None
        or parsed.path not in ("", "/")
        or parsed.query
        or parsed.fragment
    ):
        raise ValueError("Supply the approved HTTPS appliance origin only")
    url = origin.rstrip("/") + "/.well-known/mesh-node.json"
    with (
        httpx.Client(
            transport=transport, trust_env=False, timeout=8, follow_redirects=False
        ) as client,
        client.stream("GET", url, headers={"Accept": "application/json"}) as response,
    ):
        response.raise_for_status()
        data = bytearray()
        for part in response.iter_bytes():
            data.extend(part)
            if len(data) > 262144:
                raise ValueError("Oversized manifest")
    manifest = json.loads(data)
    s = manifest["settlement"]
    fields = (
        "chain",
        "chain_id",
        "bel_token",
        "splitter",
        "vouch",
        "merchant",
        "acquirer",
    )
    if s.get("protocol") != "bel-arbitrum-v0.2" or any(not s.get(k) for k in fields):
        raise ValueError("Missing settlement metadata")
    return {
        "discoveryOnly": True,
        "protocol": s["protocol"],
        "hasPricing": bool(manifest.get("pricing")),
        "hasSettlementFields": True,
    }


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("--authorized-origin", required=True)
    print(json.dumps(discover(cli.parse_args().authorized_origin)))
