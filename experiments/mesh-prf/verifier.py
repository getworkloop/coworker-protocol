"""Offline fixture. Only public certificates and verification results go to stdout."""
import hashlib
import json
from pathlib import Path
import sys
import types
import zipfile

from eth_account import Account

archive = Path.home() / "Downloads/bells-governance-references.zip"
with zipfile.ZipFile(archive) as source:
    code = source.read("bells-governance-references/implementation/wallet_auth.py")
if hashlib.sha256(code).hexdigest() != "ea465b1a9595319d1000b026044981c2318a764609d5cd2e1331a217100ab363":
    raise RuntimeError("Unexpected verifier version")
auth = sys.modules["wallet_auth"] = types.ModuleType("wallet_auth")
exec(compile(code, "wallet_auth.py", "exec"), auth.__dict__)

audience = "http://localhost:53871"
address = input()
peer = Account.create()
cert = auth.sign_delegation_cert(peer.key.hex(), subject_address=address,
                                 audience=audience, label="résumé 🤖")
print(json.dumps(cert), flush=True)
for depth, root in enumerate([address, peer.address]):
    token = input()
    verified = auth.verify_delegation_chain(token, root_wallets={root},
                                            expected_audiences={audience})
    assert verified.signer == address and verified.root == root
    assert len(verified.chain) == depth and verified.chain_id == 421614
    try:
        auth.verify_delegation_chain(token, root_wallets={Account.create().address},
                                     expected_audiences={audience})
    except auth.WalletAuthError:
        pass
    else:
        raise AssertionError("Accepted unknown root")
    print(f"PASS depth={depth} signer={verified.signer} root={root} unknown root rejected", flush=True)
