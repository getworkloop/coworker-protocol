# Workloop buys local inference with test BEL

This isolated acceptance test runs real model inference, CWR policy, EIP-712
verification, the supplied settlement guard and three supplied contracts.
**No live Mesh or Ramses GPU was exercised.** The target and tool come from
Spec 03's example. The model is a local Qwen3 1.7B GGUF running on CPU.
No personal wallet, production credential, network RPC, or PRF is required.

## Reproduce

Run from this directory with uv, Node/npm, Deno 2 and an existing local
Qwen3 1.7B GGUF. The setup fetches dependencies. The demo itself uses
cached Deno modules, in-process HTTP and a fresh in-memory PyEVM for each
paid path. It uses mesh-auth and the CWR bridge from this checkout.
Use a matching embedded RBel WASM or build it with Rust and wasm32-wasip1.

```sh
deps=$(mktemp -d)
uv venv --python 3.12 "$deps/venv"
. "$deps/venv/bin/activate"
uv pip install -r requirements.txt
npm install --prefix "$deps" --ignore-scripts solc@0.8.39 @openzeppelin/contracts@5.6.1
export NODE_MODULES="$deps/node_modules"
deno cache --node-modules-dir=none npm:ethers@6.18.0
export RBEL_WASM="$deps/rbel.wasm"
sh ../../areas/rbel/integrations/typescript/build-wasm.sh
export ARCHIVE="$HOME/Downloads/mesh-interop-dev-kit.zip"
export MODEL="$HOME/.ollama/models/blobs/sha256-3d0b790534fe4b79525fc3692950408dca41171676ed7e21db57af5c65ef6ab6"
python -B -m unittest test_discover
./run.sh
```

The model path is the existing local Ollama blob on the test machine. Set
MODEL to the equivalent absolute GGUF path elsewhere. The test uses the
original archive with SHA-256 784d37ae5edf1b8fc33758ae7eb3e69bb5d8ecaec8098c7873eda919fd51f87d.
The tested embedded WASM SHA-256 was
7b154ebf03adebb9982775e6133905a1544765ca203f47d869e67bf2672fbb6e.
Allow several minutes for fresh Deno/RBel processes. A private run directory
is printed to stderr. It contains local issuer and direct purchases.sqlite
databases, synthetic route keys and extracted kit sources. Keep that
directory private. Do not publish its contents or supply real credentials.

## What the test proves

1. A synthetic registered device answers a local Ed25519 challenge. The
   fixture serves an anonymous manifest and a fixed 100 BEL quote before
   peer signing. The client verifies Ed25519 against a pinned fixture key,
   checks the tariff and expiry, and reserves the full amount through the
   CWR bridge. RBel checks the resource, tool, caller grants and accumulated
   exposure. A second purchase exceeds the budget. No human identifier is
   sent in the peer proof.
2. The organizational signer authenticates as Workloop with an empty chain.
   Original wallet_auth.py verifies the ethers request and resolves it to
   eip712-peer-root against a local SQLite MeshDB group record. This grants no credit.
   Original BelSettlementGuard returns 402. We check the challenge against
   the manifest, local deployment, quote, request ID and accepted mode.
3. A separate Workloop treasury signs TabClaim. Its EIP-712 digest must
   match BelVouch.tabClaimDigest. An allowlisted issuer without a bond fails.
   After a 200 BEL bond, the kit SQLite tab store rejects a 99 BEL claim
   for the 100 BEL price. The valid promise allows inference without a
   settlement transaction. The original Payment-Receipt reports success
   with a tab ID. CWR stores it as outstanding.
4. Workloop then calls BelVouch.settleTab. The observer checks receipt
   success, sender, destination, TabSettled and BelSplitter.Settled events,
   each role and amount, and actual ERC-20 balance deltas. The splitter
   caller is BelVouch. Workloop pays 100 and receives 1.5 back. The merchant
   receives 97.5, acquirer 0.5 and protocol 0.5. Only after reconciliation
   does the graph bridge record a separate clearing hash.
5. A separate delegated one-hop control uses a distinct payer with no
   issuer. A merchant gas key submits BelSplitter.settle with a genuine
   BEL ReceiveWithAuthorization. Merchant receives 99, acquirer and
   protocol 0.5 each. The owner control uses a locally signed hub JWT
   verified by the original guard, with the chain client disabled.
6. Tests reject a wrong device, tampered quote, denied tool with valid
   payment, duplicate quote execution, unrelated settlement, on-chain
   replay and unauthorized receipt reads. Repeated reservations return
   pay=false. A fresh bridge process reads back the exact header. Revoking
   and restoring local permissions denies and restores access.

The evidence file contains local transaction IDs and synthetic receipt data. Gas excludes setup,
approvals and bond. Local blocks contain one transaction each, so block
balance differences are meaningful here. Public-chain finality, reorgs,
parallel merchant requests, lost responses, crash recovery and multi-call
tab accumulation remain untested. A failed purchase can leave a reservation
pending. Reconcile it before trying another payment. This harness has no
automatic resubmission and no production signing facility.

## Compatibility boundary

`stage.py` checks the entire kit digest and loads the unchanged wallet,
MeshDB, pricing, Hub JWT, settlement, tab store and contract sources into
a fresh private directory. The PyEVM transport in `local_chain.py` replaces
RPC. Synthetic upstream pricing feeds the kit's `pricing.create_quote`.
The client pins the Workloop route issuer independently of the root key.
It verifies only the 15 fields signed by the kit. It rejects the wrong
issuer and a modified target, and checks that verifying the entire HTTP
response including extra fields fails. The response status and extra
metadata are unsigned. No live pooled routing is exercised.

The HTTP handlers, model target, fixed prompt, request binding, device
login and replay cache are fixtures. The kit guard does not bind the
request body to the peer signature. The fixture binds one canonical
request ID to one payment and restricts arguments locally. CWR uses a
local SQLite bridge with no production service or remote graph sync.

## Authorized live discovery only

Once an operator provides the approved appliance origin, opt in explicitly.

```sh
python discover.py --authorized-origin "$APPROVED_APPLIANCE_ORIGIN"
```

This makes one unauthenticated HTTPS GET of /.well-known/mesh-node.json.
It rejects redirects and reports metadata presence only. Tests use mock
transport. No host is inferred from a JWT issuer or sample configuration.
There is deliberately no path from this check to a payment.

For live acceptance obtain the deployed hub and appliance revisions,
mesh.db resolution/configuration, quote endpoint and signing bytes with
pinned key, authenticated invocation/polling and retry semantics, Ramses's
actual target/tool/model and tariff, and settlement header forwarding.
Confirm the peer root registration,
audience, chain ID and ACL separately from issuer trust, minimum bond,
credit limit and clearing policy. Verify contract addresses and merchant,
acquirer, treasury and chain finality via a trusted RPC. The kit's testnet
addresses were not independently verified.
Use authorized test BEL, issuer gas and merchant relay funding only after
separate live approval. No private keys are needed from José or Ramses.
