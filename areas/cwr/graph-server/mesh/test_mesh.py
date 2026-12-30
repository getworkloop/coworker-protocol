import os
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest

from eth_account import Account
from mesh_gate import Denied, MeshGate
from reference import load_wallet

wallet = load_wallet(os.getenv("BELLS_ZIP", Path.home() / "Downloads/bells-governance-references.zip"))
AUD = "https://inference.invalid/m/example"
DOMAIN = wallet.DEFAULT_CHAIN_ID
ACTION = "inference"


class OfflineMesh(unittest.TestCase):
    def setUp(self):
        self.tmp = TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.now = 1_900_000_000
        self.root, self.person, self.agent = [Account.create() for _ in range(3)]
        self.roots = {self.root.address}
        self.a = self.cert(self.root, self.person)
        self.b = self.cert(self.root, self.person)
        self.child = self.cert(self.person, self.agent)
        self.open_gate()
        for cert in (self.a, self.b):
            self.gate.allow(cert["issuer"], cert["nonce"], ACTION)

    def open_gate(self):
        self.gate = MeshGate(wallet, Path(self.tmp.name, "local.sqlite"),
                             root_wallets=self.roots, audience=AUD, chain_id=DOMAIN,
                             clock=lambda: self.now)
        self.addCleanup(self.gate.close)

    def cert(self, source, target, domain=DOMAIN):
        return wallet.sign_delegation_cert(
            source.key, subject_address=target.address, label="same synthetic label",
            audience=AUD, exp=self.now + 300, chain_id=domain)

    def request(self, chain, signer=None, domain=DOMAIN):
        token = wallet.sign_delegated_request(
            (signer or self.agent).key, audience=AUD, chain=chain, chain_id=domain,
            timestamp=self.now)
        return wallet.format_authorization_header(token)

    def original(self, header):
        return wallet.verify_delegation_chain(
            header.removeprefix("Bearer "), root_wallets=self.roots,
            expected_audiences={AUD}, now_ts=self.now)

    def test_parent_revocation_isolated_across_restart(self):
        # Both paths share issuer, subject, label, last certificate and leaf.
        a, b = [self.a, self.child], [self.b, self.child]
        before = self.request(a)
        self.assertEqual(self.gate.admit(before, ACTION)().signer, self.agent.address)
        staged = self.gate.admit(self.request(a), ACTION)
        self.gate.revoke(self.a["issuer"], self.a["nonce"])
        with self.assertRaisesRegex(Denied, "revoked"):
            staged()
        self.gate.close()
        self.open_gate()
        for chain, signer in [(a, self.agent), ([self.a], self.person)]:
            fresh = self.request(chain, signer)
            self.assertEqual(self.original(fresh).signer, signer.address)
            with self.assertRaisesRegex(Denied, "revoked"):
                self.gate.admit(fresh, ACTION)
        independent = self.request(b)
        self.assertEqual(self.original(independent), self.gate.admit(independent, ACTION)())

    def test_child_revocation_preserves_parent(self):
        self.gate.revoke(self.child["issuer"], self.child["nonce"])
        with self.assertRaisesRegex(Denied, "revoked"):
            self.gate.admit(self.request([self.a, self.child]), ACTION)
        self.gate.admit(self.request([self.a], self.person), ACTION)()

    def test_no_replay_or_action_authority_in_reference(self):
        header = self.request([self.a, self.child])
        self.assertEqual(self.original(header), self.original(header))
        with self.assertRaisesRegex(Denied, "operation"):
            self.gate.admit(header, "settle")
        effect = self.gate.admit(header, ACTION)
        effect()
        with self.assertRaisesRegex(Denied, "already committed"):
            effect()
        self.gate.close()
        self.open_gate()
        with self.assertRaisesRegex(Denied, "replayed"):
            self.gate.admit(header, ACTION)

    def test_peer_authentication_is_not_a_local_grant(self):
        direct = self.request([], self.root)
        self.assertEqual(self.original(direct).chain, [])
        with self.assertRaisesRegex(Denied, "delegated grant"):
            self.gate.admit(direct, ACTION)
        other = self.cert(self.root, self.person)
        ungranted = self.request([other, self.child])
        self.original(ungranted)
        with self.assertRaisesRegex(Denied, "operation"):
            self.gate.admit(ungranted, ACTION)

    def test_pinned_domain_on_every_link(self):
        other = self.cert(self.person, self.agent, DOMAIN + 1)
        for header in (self.request([self.a, other]),
                       self.request([self.a, self.child], domain=DOMAIN + 1)):
            self.original(header)
            with self.assertRaisesRegex(Denied, "domain"):
                self.gate.admit(header, ACTION)

    def test_time_boundaries_and_commit_expiry(self):
        header = self.request([self.a, self.child])
        effect = self.gate.admit(header, ACTION)
        self.now += 60
        self.original(header)
        self.now += 1
        with self.assertRaises(wallet.WalletAuthError):
            self.original(header)
        with self.assertRaisesRegex(Denied, "authentication"):
            effect()
        self.now = self.a["exp"]
        with self.assertRaisesRegex(wallet.WalletAuthError, "expired"):
            self.original(self.request([self.a, self.child]))

    def test_reference_rejects_bad_path_audience_root_and_depth(self):
        header = self.request([self.a, self.child])
        for roots, audiences in [({self.person.address}, {AUD}), (self.roots, {"wrong"})]:
            with self.assertRaises(wallet.WalletAuthError):
                wallet.verify_delegation_chain(header.removeprefix("Bearer "),
                    root_wallets=roots, expected_audiences=audiences, now_ts=self.now)
        for chain in ([self.a], [self.a, self.b, self.child], [self.a] * 5,
                      [{**self.a, "label": "altered"}, self.child]):
            with self.assertRaises(wallet.WalletAuthError):
                self.original(self.request(chain))


if __name__ == "__main__":
    unittest.main(verbosity=2)
