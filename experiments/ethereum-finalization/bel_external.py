"""Independent synthetic Python wallet, typed authorization and Node receipt check."""
import json
import secrets
import subprocess
import time
from pathlib import Path

from eth_abi import encode
from eth_account import Account
from eth_utils import keccak

if not __debug__:
    raise RuntimeError("Run without -O")

payer = Account.create()
script = Path(__file__).with_name("bel_stdio.mjs")
with subprocess.Popen(["node", script, payer.address], text=True,
                      stdin=subprocess.PIPE, stdout=subprocess.PIPE) as child:
    def request(op, **fields):
        print(json.dumps(dict(op=op, **fields)), file=child.stdin, flush=True)
        return json.loads(child.stdout.readline())

    env = json.loads(child.stdout.readline())
    assert env["chainId"] == 31337 and env["caller"] == payer.address
    call_id = secrets.token_bytes(32)
    bells = 7
    amount = bells * 1_000_000
    nonce = keccak(encode(
        ["uint256", "address", "bytes32", "address", "address", "address", "uint256"],
        [31337, env["splitter"], call_id, env["merchant"], env["issuer"], env["acquirer"], amount],
    ))
    now = int(time.time())
    fields = [
        ("from", "address"), ("to", "address"), ("value", "uint256"),
        ("validAfter", "uint256"), ("validBefore", "uint256"), ("nonce", "bytes32"),
    ]
    signed = payer.sign_typed_data(
        domain_data=dict(name="Bells", version="1", chainId=31337, verifyingContract=env["bel"]),
        message_types={"ReceiveWithAuthorization": [dict(name=k, type=t) for k,t in fields]},
        message_data={"from": payer.address, "to": env["splitter"], "value": amount,
                      "validAfter": now-30, "validBefore": now+300, "nonce": nonce},
    )
    auth = {k:env[k] for k in ["chainId","caller","merchant","issuer","acquirer","bel","splitter"]}
    auth.update(callId="0x"+call_id.hex(), bells=bells, nonce="0x"+nonce.hex(),
                validAfter=now-30, validBefore=now+300, signature="0x"+bytes(signed.signature).hex())
    assert "error" in request("sign", callId=auth["callId"], bells=7)
    assert "error" in request("check", auth=dict(auth,bells=8))
    assert request("check", auth=auth) == {"valid":True}
    result = request("settle",auth=auth)
    assert "error" not in result, result
    assert result == request("verify",auth=auth,txHash=result["txHash"])
    assert result["gasPayer"] == env["merchant"] and result["nonce"] == auth["nonce"]
    assert [int(result[k]) for k in ("totalAmount","merchantAmount","issuerFee","acquirerFee","protocolFee")] == [
        amount, 6_825_000, 105_000, 35_000, 35_000]
    assert "error" in request("settle",auth=auth)
    print(json.dumps(result,indent=2))
    child.stdin.close()
    assert child.wait(timeout=10) == 0
