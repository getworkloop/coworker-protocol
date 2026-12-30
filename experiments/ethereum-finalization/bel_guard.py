"""Run the supplied guard with the kit codec and Anvil."""
import json
from pathlib import Path
import secrets
import subprocess
import sys
import tempfile
import time
from types import SimpleNamespace

from eth_abi import encode
from eth_account import Account
from eth_utils import keccak
from fastapi import Request

if not __debug__:
    raise RuntimeError("Run without -O")

here = Path(__file__).resolve().parent
archive = Path.home() / "Downloads/mesh-interop-dev-kit.zip"
sys.path.insert(0, str(here.parent / "mesh-purchase"))
from stage import stage


class BelProtocolClient:
    """Single approved call. The merchant key stays inside the Node process."""
    def __init__(self, child, payer, call_id):
        self.child = child
        self.env = json.loads(child.stdout.readline())
        self.payer = payer
        self.call_id = call_id
        self.auth = None

    def request(self, op, **args):
        print(json.dumps(dict(op=op, auth=self.auth, **args)), file=self.child.stdin, flush=True)
        result = json.loads(self.child.stdout.readline())
        if "error" in result:
            raise ValueError(result["error"])
        return result

    def settle_eip3009(self, key, auth):
        if (key != "local-merchant" or auth.caller != self.payer or auth.amount_bels != 100
                or auth.call_id != self.call_id or self.auth is not None):
            raise ValueError("not the approved purchase")
        nonce = keccak(encode(
            ["uint256", "address", "bytes32", "address", "address", "address", "uint256"],
            [auth.chain_id, auth.splitter, bytes.fromhex(auth.call_id_bytes32[2:]), auth.merchant,
             auth.issuer, auth.acquirer, auth.amount_base_units]))
        assert auth.nonce == "0x" + nonce.hex()
        self.auth = dict(chainId=auth.chain_id, bel=auth.bel_token, splitter=auth.splitter,
                         caller=auth.caller, merchant=auth.merchant, issuer=auth.issuer,
                         acquirer=auth.acquirer, callId=auth.call_id, bells=auth.amount_bels,
                         validAfter=auth.valid_after, validBefore=auth.valid_before, nonce="0x"+nonce.hex(),
                         signature=auth.r + auth.s[2:] + format(auth.v, "02x"))
        return SimpleNamespace(tx_hash=self.request("settle")["txHash"])


def run(child, payer):
    from bel_settlement.guard import BelSettlementGuard, SettlementRejectedError
    from bel_settlement.config import ChainDeployment, MerchantEndpointConfig
    from bel_settlement.eip3009 import sign_settlement_authorization

    call_id = "0x"+secrets.token_hex(32)
    client = BelProtocolClient(child, payer.address, call_id)
    e = client.env
    config = MerchantEndpointConfig(
        deployment=ChainDeployment(chain_id=e["chainId"], rpc_url=e["rpcUrl"],
                                   bel_token=e["bel"], splitter=e["splitter"],
                                   vouch=e["vouch"], protocol_treasury=e["treasury"]),
        merchant_address=e["merchant"], acquirer_address=e["acquirer"],
        relayer_private_key="local-merchant")
    guard = BelSettlementGuard(config, client=client, tab_store=object())

    def buy(header=None):
        headers = [] if not header else [(b"payment-signature",header.encode())]
        request = Request({"type":"http","headers":headers})
        return guard.authorize_request(request,price_bels=100,call_id=call_id)

    try:
        buy()
    except SettlementRejectedError as exc:
        assert exc.status_code == 402
        quote = exc.body["challenge"]
    else:
        raise AssertionError("missing 402")
    assert quote["amount"] == {"value":"100","assetCode":"BEL","assetScale":0}
    assert quote["call_id"] == call_id
    for field, source in [("chain_id","chainId"),("bel_token","bel"),("splitter","splitter"),
                          ("merchant","merchant"),("acquirer","acquirer")]:
        assert quote[field] == e[source]
    def sign(identifier):
        return sign_settlement_authorization(
            chain_id=quote["chain_id"],bel_token=quote["bel_token"],splitter=quote["splitter"],
            merchant=quote["merchant"],acquirer=quote["acquirer"],caller_private_key=payer.key.hex(),
            amount_bels=100,call_id=identifier,valid_before=int(time.time())+300).to_header_value()
    try:
        buy(sign("0x"+secrets.token_hex(32)))
    except ValueError as exc:
        assert str(exc) == "not the approved purchase"
    else:
        raise AssertionError("wrong order")
    result = buy(sign(call_id))
    assert result.call_id == call_id and result.mode == "off_us_eip3009" and result.paid_bels == 100
    receipt = client.request("verify", txHash=result.tx_hash)
    assert [receipt[k] for k in ("merchantAmount","issuerFee","acquirerFee","protocolFee")] == [
        "99000000","0","500000","500000"]
    print(json.dumps(dict(challenge=quote,receipt=receipt),indent=2))
    guard.close()


with tempfile.TemporaryDirectory() as tmp:
    stage(archive, Path(tmp))
    sys.path.insert(0, tmp)
    payer = Account.create()
    with subprocess.Popen(["node", here/"bel_stdio.mjs", payer.address],
                          text=True, stdin=subprocess.PIPE, stdout=subprocess.PIPE) as child:
        run(child, payer)
        child.stdin.close()
        assert child.wait(timeout=10) == 0
