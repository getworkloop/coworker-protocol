"""Run the pinned Python verifier straight from the supplied reference archive."""
from pathlib import Path
import base64
import hashlib
import json
import sys
import types
import zipfile

from eth_utils import keccak

HERE = Path(__file__).resolve().parent
PIN = "ea465b1a9595319d1000b026044981c2318a764609d5cd2e1331a217100ab363"
ENTRY = "bells-governance-references/implementation/wallet_auth.py"


def reference(archive):
    with zipfile.ZipFile(archive) as source:
        code = source.read(ENTRY)
    if hashlib.sha256(code).hexdigest() != PIN:
        raise ValueError("Reference changed. Review before using.")
    module = types.ModuleType("wallet_auth")
    sys.modules[module.__name__] = module
    exec(compile(code, ENTRY, "exec"), module.__dict__)
    return module


def test(auth, v):
    now = v["timestamp"]
    token = v["header"].removeprefix("Bearer ")
    assert token.startswith("eip712.")

    def verify(raw=token, root=v["peer"], aud=v["audience"], ts=now):
        return auth.verify_delegation_chain(
            raw, root_wallets={root}, expected_audiences={aud}, now_ts=ts
        )

    direct = auth.sign_delegated_request(
        keccak(text="synthetic-mesh-test-only/peer"), audience=v["audience"],
        chain=[], timestamp=now, chain_id=v["chainId"], nonce_hex=keccak(text="direct").hex()
    )
    assert auth.format_authorization_header(direct) == v["direct"]
    peer = verify(raw=direct)
    assert peer.chain == [] and peer.signer == peer.root == v["peer"]
    result = verify()
    assert result.root == v["peer"] and result.signer == v["assistant"]
    assert result.chain_id == v["chainId"] and result.timestamp == now
    assert result.chain[0].subject == result.chain[1].issuer == v["person"]
    assert result.label == "person@workloop.test"
    assert len({v[k] for k in ("peer", "person", "assistant", "payer")}) == 4

    # Recreate every byte independently with the original Python signing functions.
    def key(role):
        return keccak(text="synthetic-mesh-test-only/" + role)

    certs = [
        auth.sign_delegation_cert(
            key(role), subject_address=c["subject"], audience=v["audience"],
            label=c["label"], exp=c["exp"], chain_id=v["chainId"], nonce_hex=c["nonce"]
        )
        for role, c in zip(("peer", "person"), v["chain"], strict=True)
    ]
    assert certs == v["chain"]
    encoded = auth.sign_delegated_request(
        key("assistant"), audience=v["audience"], chain=certs, timestamp=now,
        chain_id=v["chainId"], nonce_hex=keccak(text="request").hex()
    )
    assert auth.format_authorization_header(encoded) == v["header"]
    assert verify() == result  # stateless verification, no nonce store here
    payload = json.loads(base64.urlsafe_b64decode(encoded + "==="))
    payload["chain"][0]["label"] = "other"
    edited = base64.urlsafe_b64encode(json.dumps(payload).encode()).decode()

    def reject(**kwargs):
        try:
            verify(**kwargs)
        except auth.WalletAuthError:
            return
        raise AssertionError("accepted invalid vector")

    reject(raw=edited)
    reject(root=v["payer"])
    reject(aud="https://other.test/m/workloop")
    reject(ts=now + 61)
    for role, chain, ts in [
        ("payer", certs, now), ("assistant", list(reversed(certs)), now),
        ("assistant", certs, now + 120)
    ]:
        reject(raw=auth.sign_delegated_request(
            key(role), audience=v["audience"], chain=chain, timestamp=ts
        ), ts=ts)
    print("PASS exact Python signatures and headers, direct peer and 2 hops, 7 denials, stateless repeat accepted")


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("Run without -O")
    archive = sys.argv[1] if len(sys.argv) > 1 else Path.home() / "Downloads/bells-governance-references.zip"
    test(reference(archive), json.loads((HERE / "vector.json").read_text()))
