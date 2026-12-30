"""Local CWR admission for an unmodified Moldable Mesh wallet bearer.

The host supplies policy, operation and clock. The peer supplies only the
Authorization value. Nothing in this module performs settlement.
"""

import base64
import json
import sqlite3
import time


class Denied(PermissionError):
    pass


class MeshGate:
    def __init__(self, wallet_auth, path, *, root_wallets, audience, chain_id, clock=time.time):
        self.wallet = wallet_auth
        self.roots = {wallet_auth.normalize_wallet_address(w) for w in root_wallets}
        self.audience = audience.strip().rstrip("/")
        self.chain_id = chain_id
        self.now = clock
        self.db = sqlite3.connect(path)
        self.db.executescript("""
            CREATE TABLE IF NOT EXISTS allowed(
                audience TEXT, domain TEXT, issuer TEXT, nonce TEXT, action TEXT,
                PRIMARY KEY(audience,domain,issuer,nonce,action));
            CREATE TABLE IF NOT EXISTS revoked(
                audience TEXT, domain TEXT, issuer TEXT, nonce TEXT,
                PRIMARY KEY(audience,domain,issuer,nonce));
            CREATE TABLE IF NOT EXISTS requests(
                audience TEXT, domain TEXT, signer TEXT, nonce TEXT, action TEXT,
                committed INTEGER NOT NULL DEFAULT 0,
                PRIMARY KEY(audience,domain,signer,nonce));
        """)

    def close(self):
        self.db.close()

    def _grant_key(self, issuer, nonce):
        raw = bytes.fromhex(nonce.removeprefix("0x"))
        if len(raw) != 32:
            raise ValueError("Expected certificate nonce")
        return (self.audience, str(self.chain_id),
                self.wallet.normalize_wallet_address(issuer), raw.hex())

    def allow(self, issuer, nonce, action):
        """Local administrator only. Scope one root certificate to an operation."""
        key = self._grant_key(issuer, nonce)
        if key[2] not in self.roots:
            raise Denied("unknown root")
        with self.db:
            self.db.execute("INSERT OR IGNORE INTO allowed VALUES(?,?,?,?,?)", (*key, action))

    def revoke(self, issuer, nonce):
        """Local administrator only. Monotone tombstone, including intermediate links."""
        with self.db:
            self.db.execute("INSERT OR IGNORE INTO revoked VALUES(?,?,?,?)",
                            self._grant_key(issuer, nonce))

    def _verify(self, header):
        if not header.startswith("Bearer eip712."):
            raise Denied("expected Mesh wallet bearer")
        encoded = header.removeprefix("Bearer ")
        try:
            result = self.wallet.verify_delegation_chain(
                encoded, root_wallets=self.roots, expected_audiences={self.audience},
                now_ts=int(self.now()))
        except self.wallet.WalletAuthError as exc:
            raise Denied("invalid Mesh authentication") from exc
        # VerifiedDelegation omits chain_id. Read only the domain of each
        # already signature-checked link from the same authenticated bytes.
        raw = encoded.removeprefix("eip712.").strip()
        payload = json.loads(base64.urlsafe_b64decode(raw + "=" * (-len(raw) % 4)).decode())
        if (result.chain_id != self.chain_id or
                any(c["chain_id"] != self.chain_id for c in payload.get("chain") or [])):
            raise Denied("wrong signing domain")
        if not result.chain:
            raise Denied("this handler requires a delegated grant")
        return result

    def _check(self, result, action):
        links = [self._grant_key(c.issuer, c.nonce) for c in result.chain]
        for key in links:
            if self.db.execute(
                    "SELECT 1 FROM revoked WHERE audience=? AND domain=? AND issuer=? AND nonce=?",
                    key).fetchone():
                raise Denied("revoked delegation")
        if not self.db.execute(
                "SELECT 1 FROM allowed WHERE audience=? AND domain=? AND issuer=? AND nonce=? AND action=?",
                (*links[0], action)).fetchone():
            raise Denied("operation not granted")
        return (self.audience, str(self.chain_id), result.signer, result.nonce)

    def admit(self, header, action):
        """Consume a request nonce and return a one-shot local commit function."""
        with self.db:
            self.db.execute("BEGIN IMMEDIATE")
            result = self._verify(header)
            key = self._check(result, action)
            inserted = self.db.execute(
                "INSERT OR IGNORE INTO requests VALUES(?,?,?,?,?,0)", (*key, action))
            if not inserted.rowcount:
                raise Denied("replayed request")

        def commit():
            # Recheck under the same write lock as the synthetic local effect.
            with self.db:
                self.db.execute("BEGIN IMMEDIATE")
                verified = self._verify(header)
                current = self._check(verified, action)
                updated = self.db.execute(
                    "UPDATE requests SET committed=1 WHERE audience=? AND domain=? AND signer=? "
                    "AND nonce=? AND action=? AND committed=0", (*current, action))
                if not updated.rowcount:
                    raise Denied("already committed")
                return verified

        return commit
