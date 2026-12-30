# Exit with an existing Mesh delegation

Keep the existing peer's audience and signing chain intact. Store the
certificate chain and exact receipt independently of Workloop. A surviving
personal or assistant wallet signs each fresh request. Never put the
private wallet, request bearer, payment authorization, recovery secret or
Workloop issuer key in this export.

**Observed with the supplied verifier.** The same Workloop → person →
assistant vector passed after a 90-second simulated kit restore with a
new request signature. The old request exceeded the 60-second window.
After a simulated 24-hour guardian wait the receipt and delegation bytes
still matched but authentication failed. This vector's leaf certificate
lasts 120 seconds and its parent lasts 900. The verifier checks every
link. An outage does not stop those clocks.

| Surviving material or change | What the peer needs |
| --- | --- |
| Unexpired certificates, original signer and same trusted audience | Fresh signed request. Original issuer need not be online. |
| Lost leaf with an available delegated parent | Parent may sign a new child within the four-link limit. Check the new signer's member mapping and local grants. |
| Expired parent, only lost issuer trusted | Existing trusted authority must issue a new chain, or peer explicitly pins an independently controlled root. |
| New graph passkey or guardian recovery alone | Neither signs a Mesh wallet request. Obtain fresh delegation or peer trust for a separate wallet. |
| Peer removes the Workloop root or changes audience | Prior chain fails. Arrange new trust or correctly addressed delegation. |
| Only a receipt survives | Keep it for reconciliation. It grants no access, spending authority or entitlement to repeat a call. |

For durable independence, arrange an independent issuer or user root
in the peer's existing `peer_wallets` before loss if the peer agrees.
Direct peer-root trust may grant group access, so check scope before
requesting it. José's `resolve_delegated_member` checks signer then
certified label against enabled nonprivileged records, then falls back
to a configured peer group principal. Root or signer changes can change
that result. Resource access remains subject to the peer's Cedar policy.
A CWP controller change does not revoke outstanding Mesh delegations.
Keep them short and agree on peer-side root withdrawal and renewed grants.
This recovery test does not exercise the member DB, HTTP server or Cedar.
These tests exercise verifier calls and synthetic trust sets only.

## Receipt handoff for the purchase runner

Call `portable.seal` with independent 32-byte archive key, exact audience,
delegated signer address, public certs, raw Payment-Receipt value, call ID,
payer and merchant addresses. Persist the ciphertext apart from the key.
Pass the same key, pinned audience, signer and ciphertext to
`portable.restore`. Preserve separate evidence for original quote, usage,
ledger or chain, contract, event and invoice as appropriate. Never replay
an authorization to check whether a payment happened.

The helper accepts the observed guard's on-us, direct and issuer-tab
formats plus a Spec 03 internal tally fixture. It preserves the header
verbatim and checks a narrow successful whole-BEL profile. It does not
authenticate the merchant. The guard emits unsigned base64url JSON.
The authenticated local archive protects integrity after capture only.
A direct reference needs independent transaction and settlement-event
checks. A tab reference is a claim requiring later reconciliation.
A local tally reference depends on the originating ledger or an independent
verified export. An on-us call can cost zero. Keep payer, delegation,
recovery and archive keys separate. Losing the payer requires independent
payment recovery or a new payer and fresh authorization.

## Reproduce

The test reads the adjacent synthetic mesh-auth vector. Use Python 3.12, Deno 2.9.8 and cached ethers 6.18.0.

```sh
v=$(mktemp -d)
deno cache --node-modules-dir=none npm:ethers@6.18.0
uv venv --python 3.12 "$v/venv"
uv pip install --python "$v/venv/bin/python" web3==8.0.0 fastapi httpx cryptography python-dotenv
"$v/venv/bin/python" -B experiments/mesh-exit/test_exit.py "$HOME/Downloads/mesh-interop-dev-kit.zip"
```

All three tests passed. Python denies socket operations during the run.
Deno uses cached packages and denies network access. The test loads
the unchanged wallet verifier and SettlementDecision from the development
kit via the purchase harness's SHA-256 pinned loader.
The fixture makes no purchase. Synthetic receipt fields exercise the
original formatter. The internal-tally header uses the documented schema.

The encrypted bundle passes through a local recovery fixture with a simulated challenge and head.
An independent synthetic wallet remains available for signing. The
graph does not mint a replacement Mesh identity. This experiment makes
no claim of live endpoint acceptance, payment settlement or entitlement
continuity. No Mesh changes are required for the tested formats.
