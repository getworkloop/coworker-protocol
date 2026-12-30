# Offline Moldable Mesh delegation at a CWR boundary

Use Jose's original wallet verifier for peer authentication. Keep local
authorization at the resource. This experiment has no finalizer, gossip,
blockchain, issuer lookup or Workloop service dependency. The peer sends
the ordinary `Authorization: Bearer eip712.…` value. No additional header,
registration, change to Jose's signing domain or new token format is needed.

## Run against the supplied snapshot

From this directory with Python 3.12 and cached dependencies, run

```sh
export BELLS_ZIP="$HOME/Downloads/bells-governance-references.zip"
uv run --offline --no-project --python 3.12 --with eth-account==0.13.7 \
  --with pydantic==2.12.5 python -B test_mesh.py
```

Alternatively run `python -B test_mesh.py` in an environment with the
packages installed. Seven tests passed with the versions above and with
eth-account 0.14.0 plus Pydantic 2.14.4. Tests use temporary SQLite files,
fresh synthetic keys, an invalid DNS suffix and a controlled clock.
[reference.py](reference.py) reads only the reviewed
`bells-governance-references/implementation/wallet_auth.py` entry and
checks SHA-256 before importing its unchanged bytes. The archive and
credentials are not copied into the repository.

## What each side decides

| Case | Original verify_delegation_chain | Local inference handler |
| --- | --- | --- |
| Trusted direct root request | Accepts | Requires explicit delegated scope |
| Valid delegated request with no operation grant | Accepts | Denies |
| New request using locally revoked certificate A | Accepts through certificate expiry | Denies A and descendants |
| Independent certificate B to the same wallet and agent | Accepts | Still allowed |
| Identical signed request repeated inside TTL | Accepts twice | Consumes nonce once across restart |
| Individually valid signatures with differing chain IDs | Accepts | Pins every link and the request |
| Wrong audience, unknown root, broken path, altered certificate or fifth link | Rejects | Denies |
| Request age 60 seconds, then 61 | Accepts then rejects with default TTL | Rechecks at commit |
| Certificate exactly at expiry | Rejects | Denies |

The EIP-712 request authenticates the signer, audience, exact chain digest,
timestamp and request nonce under the domain. It does not sign a method,
path, prompt, quote, amount, operation or payment. Certificate expiration
and request age are separate. A holder can sign another request while
its delegation is valid. Short request TTL alone cannot implement revocation.

## Purchase host integration

The trusted host provides the verified module, endpoint, root set, chain
ID and action. Provision a grant separately through the local operator.
Never let a request choose its own action, roots or grant. For example,

```python
from mesh_gate import MeshGate

gate = MeshGate(wallet_auth, private_db, root_wallets={peer_address},
                audience=mesh_url, chain_id=421614)
gate.allow(peer_address, grant_a["nonce"], "inference")
gate.allow(peer_address, grant_b["nonce"], "inference")
pending = gate.admit(authorization_header, "inference")
# Perform independent resource and quote checks here.
verified = pending()
# A later trusted operator decision can revoke just this delegation.
gate.revoke(peer_address, grant_a["nonce"])
gate.close()
```

Use verified.chain for the full delegation path. Grant identifiers use
the endpoint, signing domain, normalized issuer and signed certificate
nonce. Issuers must generate a fresh nonce per grant. The local rule here
permits descendants of a scoped root grant, subject to every intervening
revocation. Labels never grant access. A tombstone survives re-allowing
the same identifier. Issue a fresh certificate for a new grant.

The test uses two distinct root certificates for the **same** subject,
label, leaf and downstream certificate. It revokes A between admission
and commit, reopens SQLite and makes fresh requests under both paths.
A separate test revokes only the intermediate certificate.

[mesh_gate.py](mesh_gate.py) models a trusted CWR host adapter. Its
transactional effect is a synthetic local request record. It does not
atomically cover external inference, payment or settlement. The caller must
still enforce resource ACLs, body integrity, quote binding and idempotency,
and use private authenticated transport. The supplied guard's On-Us logic
checks a Hub JWT or a separate owner authorization. A Mesh delegation by
itself proves neither payment nor an On-Us exemption. No live Mesh server,
member database, Cedar engine or payment service was exercised here.

A local revocation has no effect at an unaware peer. Provision revocations
at each enforcing resource or use short-lived grants and stop renewing them.
This example assumes trusted local storage, reliable time, one connection
per worker and a single configured audience. Production needs request size
limits, bounded replay retention accounting for clock skew, administrative
authentication and audit. The original verifier remains stateless.
