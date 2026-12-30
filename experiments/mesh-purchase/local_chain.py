"""Single-use PyEVM merchant adapter. No external provider or key inputs."""

import json
from pathlib import Path
from types import SimpleNamespace

from eth_account import Account
from web3 import EthereumTesterProvider, Web3
from web3.logs import DISCARD

from bel_settlement.config import ZERO_ADDRESS, ChainDeployment


class LocalChain:
    def __init__(self, payer):
        self.w = Web3(EthereumTesterProvider())
        self.eth = self.w.eth
        self.deployer, self.merchant, self.acquirer, self.treasury, self.relayer = (
            self.eth.accounts[:5]
        )
        self.relay_key = self.w.provider.ethereum_tester.backend.account_keys[
            4
        ].to_hex()
        self.payer = payer
        self.token = self.deploy("BEL", self.deployer, 1000_000_000)
        self.splitter = self.deploy("BelSplitter", self.token.address, self.treasury)
        self.vouch = self.deploy(
            "BelVouch", self.token.address, self.splitter.address, 604800
        )
        self.deployment = ChainDeployment(
            rpc_url="memory://",
            chain_id=self.eth.chain_id,
            bel_token=self.token.address,
            splitter=self.splitter.address,
            vouch=self.vouch.address,
            protocol_treasury=self.treasury,
        )
        self.issuer = self.eth.accounts[6]
        for recipient in (payer, self.issuer):
            self.token.functions.transfer(recipient, 500_000_000).transact(
                {"from": self.deployer}
            )
        self.token.functions.approve(self.vouch.address, 300_000_000).transact(
            {"from": self.issuer}
        )
        self.start = self.eth.block_number

    def deploy(self, name, *args):
        artifact = json.loads(Path("compiled.json").read_text())[name + ".sol"][name]
        contract = self.eth.contract(
            abi=artifact["abi"], bytecode=artifact["evm"]["bytecode"]["object"]
        )
        tx = contract.constructor(*args).transact({"from": self.deployer})
        return self.eth.contract(
            address=self.eth.get_transaction_receipt(tx).contractAddress,
            abi=artifact["abi"],
        )

    def settle_eip3009(self, key, auth):
        settle = self.splitter.functions.settle(
            Web3.to_bytes(hexstr=auth.call_id_bytes32),
            auth.caller,
            auth.merchant,
            auth.issuer,
            auth.acquirer,
            auth.amount_base_units,
            auth.valid_after,
            auth.valid_before,
            auth.v,
            Web3.to_bytes(hexstr=auth.r),
            Web3.to_bytes(hexstr=auth.s),
        )
        tx = settle.build_transaction(
            {
                "from": self.relayer,
                "nonce": self.eth.get_transaction_count(self.relayer),
            }
        )
        ref = self.eth.send_raw_transaction(
            Account.sign_transaction(tx, key).raw_transaction
        )
        if self.eth.get_transaction_receipt(ref).status != 1:
            raise ValueError("reverted")
        return SimpleNamespace(tx_hash=Web3.to_hex(ref))

    def bond(self):
        self.vouch.functions.bondAsIssuer(200_000_000).transact({"from": self.issuer})
        self.start = self.eth.block_number

    def is_trusted_issuer(self, issuer, minimum):
        return self.vouch.functions.isTrustedIssuer(issuer, minimum * 10**6).call()

    def issuer_stake_bels(self, issuer):
        return self.vouch.functions.issuerStake(issuer).call() // 10**6

    def tab_settled(self, tab_id):
        return self.vouch.functions.settledTabs(bytes.fromhex(tab_id[2:])).call()

    def clear(self, claim):
        tab = Web3.to_bytes(hexstr=claim.tab_id_bytes32)
        issuer, merchant = claim.issuer, claim.merchant
        acquirer, amount = claim.acquirer, claim.owed_base_units
        if (
            issuer != self.issuer
            or merchant != self.merchant
            or acquirer != self.acquirer
            or amount != 100_000_000
        ):
            raise ValueError("Unexpected tab")
        tx = self.vouch.functions.settleTab(tab, merchant, acquirer, amount).transact(
            {"from": issuer}
        )
        return Web3.to_hex(tx)

    def reconcile(self, reference, call_id, tab):
        receipt = self.eth.get_transaction_receipt(reference)
        events = self.splitter.events.Settled().process_receipt(receipt, errors=DISCARD)
        cid = bytes.fromhex(call_id[2:])
        if tab:
            cleared = self.vouch.events.TabSettled().process_receipt(
                receipt, errors=DISCARD
            )
            if (
                len(cleared) != 1
                or cleared[0].address != self.vouch.address
                or dict(cleared[0].args)
                != {
                    "tabId": cid,
                    "issuer": self.issuer,
                    "merchant": self.merchant,
                    "acquirer": self.acquirer,
                    "amount": 100_000_000,
                }
                or not self.tab_settled(call_id)
                or self.issuer_stake_bels(self.issuer) != 200
            ):
                raise ValueError("unmatched tab")
        # Independent fixed 100 BEL policy. For settleApproved the caller is BelVouch.
        issuer_fee = 1_500_000 if tab else 0
        expected = {
            "callId": cid,
            "caller": self.vouch.address if tab else self.payer,
            "merchant": self.merchant,
            "issuer": self.issuer if tab else ZERO_ADDRESS,
            "acquirer": self.acquirer,
            "totalAmount": 100_000_000,
            "merchantAmount": 99_000_000 - issuer_fee,
            "issuerFee": issuer_fee,
            "acquirerFee": 500_000,
            "protocolFee": 500_000,
        }
        if (
            receipt.status != 1
            or receipt["from"] != (self.issuer if tab else self.relayer)
            or receipt["to"] != (self.vouch.address if tab else self.splitter.address)
            or len(events) != 1
            or events[0].address != self.splitter.address
            or dict(events[0].args) != expected
        ):
            raise ValueError("unmatched settlement")
        for who, delta in [
            (self.merchant, 99_000_000 - issuer_fee),
            (self.acquirer, 500_000),
            (self.treasury, 500_000),
            (self.payer, 0 if tab else -100_000_000),
            (self.issuer, -98_500_000 if tab else 0),
            (self.vouch.address, 0),
            (self.splitter.address, 0),
        ]:
            balance = self.token.functions.balanceOf(who)
            block = receipt.blockNumber
            if (
                balance.call(block_identifier=block)
                - balance.call(block_identifier=block - 1)
                != delta
            ):
                raise ValueError("distribution mismatch")
        return receipt.gasUsed
