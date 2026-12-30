"""Synthetic offline interoperability test. No wallet or header is printed."""
import base64
import json
from pathlib import Path
import secrets
import subprocess
from eth_utils import keccak
import sys
import tempfile
import time
import unittest

from cryptography.exceptions import InvalidTag
from eth_account import Account

from portable import inspect_receipt, restore, seal
from reference import load


def offline(event, _args):
    if event.startswith("socket."):
        raise RuntimeError("network disabled")


sys.addaudithook(offline)
wallet, Decision = load(Path(sys.argv.pop(1)))
AUD = "https://peer.test/m/example"


def certificate(root, delegate, expiry):
    return wallet.sign_delegation_cert(
        root.key.hex(), subject_address=delegate.address, audience=AUD,
        label="synthetic-user", exp=expiry,
    )


def request(signer, certs, now):
    encoded = wallet.sign_delegated_request(
        signer.key.hex(), audience=AUD, chain=certs, timestamp=now,
    )
    return wallet.format_authorization_header(encoded)


def verify(header, trusted, now, audience=AUD):
    return wallet.verify_delegation_chain(
        header.removeprefix("Bearer "), root_wallets={trusted},
        expected_audiences={audience}, now_ts=now,
    )


def synthetic_receipt(mode, payer, merchant):
    return Decision(
        mode=mode, paid_bels=0 if mode == "on_us" else 42,
        caller=payer, merchant=merchant, call_id=secrets.token_hex(16),
        tx_hash="0x" + secrets.token_hex(32) if mode == "off_us_eip3009" else None,
        tab_id=secrets.token_hex(32) if mode == "off_us_issuer_tab" else None,
    )


class Exit(unittest.TestCase):
    def test_exit(self):
        root, user, payer, merchant, replacement = [Account.create() for _ in range(5)]
        self.assertEqual(len({x.address for x in (root, user, payer, merchant, replacement)}), 5)
        now = int(time.time())
        trusted = root.address
        cert = certificate(root, user, now + 3600)
        old_header = request(user, [cert], now)
        original = verify(old_header, trusted, now)
        self.assertEqual(original.signer, user.address)

        decision = synthetic_receipt("off_us_eip3009", payer.address, merchant.address)
        header = decision.payment_receipt_header()
        key = secrets.token_bytes(32)  # Independent storage, separate from all wallets.
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "snapshot.bin"
            path.write_bytes(seal(key, AUD, user.address, [cert], header,
                                  decision.call_id, payer.address, merchant.address))
            del root, cert, payer, decision
            sealed = path.read_bytes()
        with self.assertRaises(InvalidTag):
            restore(key, AUD, user.address, sealed[:-1] + bytes([sealed[-1] ^ 1]))
        with self.assertRaises(InvalidTag):
            restore(key, AUD, replacement.address, sealed)
        data = restore(key, AUD, user.address, sealed)
        self.assertEqual(data["Payment-Receipt"], header)
        self.assertNotIn(old_header, json.dumps(data))
        self.assertNotIn(user.key.hex(), json.dumps(data))

        # Workloop is unavailable. A fresh request signed independently works
        # only while the certificate and peer's root trust still hold.
        with self.assertRaises(wallet.WalletAuthError):
            verify(old_header, trusted, now + 90)
        fresh = request(user, data["chain"], now + 90)
        verified = verify(fresh, trusted, now + 90)
        self.assertEqual((verified.root, verified.signer, verified.label),
                         (original.root, original.signer, original.label))
        with self.assertRaises(wallet.WalletAuthError):
            verify(fresh, trusted, now + 90, AUD + "-other")
        with self.assertRaises(wallet.WalletAuthError):
            verify(fresh, replacement.address, now + 90)
        with self.assertRaises(wallet.WalletAuthError):
            verify(request(replacement, data["chain"], now + 90), trusted, now + 90)
        with self.assertRaises(wallet.WalletAuthError):
            verify(request(user, data["chain"], now + 3600), trusted, now + 3600)

        # The surviving user can issue a child cert without Workloop.
        child = certificate(user, replacement, now + 7200)
        chain = [*data["chain"], child]
        self.assertEqual(verify(request(replacement, chain, now + 90), trusted,
                                now + 90).signer, replacement.address)
        with self.assertRaises(wallet.WalletAuthError):
            verify(request(replacement, chain, now + 3601), trusted, now + 3601)

        # After 24 hours the original parent has expired. Trust reconfiguration
        # is an explicit synthetic peer decision, never a consequence of restore.
        later = now + 86400
        direct = request(user, [], later)
        with self.assertRaises(wallet.WalletAuthError):
            verify(direct, trusted, later)
        self.assertEqual(verify(direct, user.address, later).root, user.address)
        another = Account.create()
        rotated = request(replacement, [certificate(another, replacement, later + 300)], later)
        with self.assertRaises(wallet.WalletAuthError):
            verify(rotated, trusted, later)
        self.assertEqual(verify(rotated, another.address, later).signer, replacement.address)

    def test_peer_vector_through_both_recoveries(self):
        vector = json.loads((Path(__file__).resolve().parents[1] / "mesh-auth/vector.json").read_text())
        peer, audience = vector["peer"], vector["audience"]
        now = vector["timestamp"]
        before = verify(vector["header"], peer, now, audience)
        # Identity worker's public, synthetic deterministic test fixture.
        leaf = Account.from_key(keccak(text="synthetic-mesh-test-only/assistant"))
        self.assertEqual(leaf.address, before.signer)
        receipt = synthetic_receipt("off_us_eip3009", vector["payer"], Account.create().address)
        raw = receipt.payment_receipt_header()
        key = secrets.token_bytes(32)
        exported = seal(key, audience, leaf.address, vector["chain"], raw, receipt.call_id,
                        vector["payer"], receipt.merchant)
        for method in ("kit", "guardians"):
            with self.subTest(method=method):
                result = json.loads(subprocess.check_output([
                    "deno", "run", "--cached-only", "--no-lock", "--deny-net",
                    "--allow-env=WS_NO_BUFFER_UTIL,WS_NO_UTF_8_VALIDATE",
                    "--allow-read", "--allow-write", str(Path(__file__).with_name("recover.ts")), method,
                ], input=exported.hex().encode()))
                data = restore(key, audience, leaf.address, bytes.fromhex(result["sealed"]))
                self.assertEqual(data["Payment-Receipt"], raw)
                self.assertEqual(data["chain"], vector["chain"])
                later = now + result["seconds"]
                with self.assertRaises(wallet.WalletAuthError):
                    verify(vector["header"], peer, later, audience)
                fresh = wallet.sign_delegated_request(
                    leaf.key.hex(), audience=audience, chain=data["chain"], timestamp=later,
                    chain_id=vector["chainId"],
                )
                if method == "kit":
                    after = verify(fresh, peer, later, audience)
                    self.assertEqual((before.signer, before.root), (after.signer, after.root))
                else:
                    with self.assertRaisesRegex(wallet.WalletAuthError, "expired"):
                        verify(fresh, peer, later, audience)

    def test_receipts(self):
        payer, merchant = Account.create().address, Account.create().address
        for mode in ("on_us", "off_us_issuer_tab", "off_us_eip3009"):
            decision = synthetic_receipt(mode, payer, merchant)
            body = inspect_receipt(decision.payment_receipt_header())
            self.assertEqual(body["reference"], decision.tx_hash or decision.tab_id or decision.call_id)
            self.assertEqual(body["amount"]["value"], str(decision.paid_bels))
        # Spec 03 internal tally fixture.
        body.update(method="mesh-bel", reference="local-ledger-row")
        del body["mode"]
        def encoded():
            return base64.urlsafe_b64encode(json.dumps(body).encode()).rstrip(b"=").decode()
        self.assertEqual(inspect_receipt(encoded()), body)
        for invalid in (1, False, "0"):
            body["amount"]["assetScale"] = invalid
            with self.assertRaises(ValueError):
                inspect_receipt(encoded())
        body["amount"].update(assetScale=0, value="0.1")
        with self.assertRaises(ValueError):
            inspect_receipt(encoded())


if __name__ == "__main__":
    unittest.main(verbosity=2)
