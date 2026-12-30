# Direct BEL settlement for the inference runner

Use Node 22+ with npm, unzip and the supplied mesh-interop-dev-kit.zip
in Downloads. From the repository root run

```sh
d=experiments/ethereum-finalization
npm ci --prefix "$d" --no-audit --no-fund
node --test "$d/bel_test.mjs"
node "$d/bel_stdio.mjs"
```

[bel_stdio.mjs](bel_stdio.mjs) speaks one JSON object per line on stdin/stdout.
The first output contains chainId (31337), rpcUrl (local only), bel, splitter,
vouch, treasury, caller, merchant, issuer, acquirer and deployments. All addresses
are fresh. An optional first CLI argument is a synthetic buyer address for
external signing instead of the generated test wallet. An optional second
argument selects the archive. No real keys or RPC URLs are accepted.

* Send `{"op":"sign","callId":"0x…","bells":7}` with a full bytes32 hex ID.
  The result is the auth object. Set issuer and/or acquirer to the zero
  address to waive the respective fee. The default is the four-party split.
  The buyer starts with zero ETH and one billion synthetic BEL.
* For external signing supply the same auth fields yourself. Use checksummed
  or lowercase caller, merchant, issuer, acquirer, bel and splitter, integer
  chainId, callId, whole bells, integer Unix validAfter and validBefore,
  hex nonce and serialized signature. The nonce is the splitter's
  computeAuthorizationNonce with amount in base units. The EIP-712 domain is
  Bells, version 1, local chain ID and BEL token. The ReceiveWithAuthorization
  fields are from=caller, to=splitter, value=bells times 1000000, validAfter,
  validBefore and nonce. WebAuthn does not provide this wallet signature.
* Send an object with op check, settle or verify and field auth. Check validates
  the signature and bindings. The contract enforces time, funds and single use.
  Settle submits from the merchant wallet. Verify also takes txHash and checks
  the mined transaction against the original authorization. Monetary results
  are decimal strings in base units. Errors contain an error field. Close stdin
  or send `{"op":"close"}` to stop the local node.
* The application must compare call ID, recipients and exact price to its
  independently approved quote before payment and verify against the retained
  auth before releasing a result. Changing any signed settlement parameter
  breaks verification. A different valid authorization can still pay the same
  call ID with different terms. The application owns request idempotency.

[bel.mjs](bel.mjs) reads only the three pinned Solidity files from the supplied
archive, compiles unchanged source with solc 0.8.39 and OpenZeppelin 5.6.1,
then deploys on an isolated Anvil 1.7.1 Osaka node. BelVouch is provisioned,
with no staking or credit tabs in this direct path. The verifier compares
the canonical receipt, exact calldata, signer and chain, AuthorizationUsed,
Settled, consumed nonce, all token balance deltas and ETH gas expenditure.
This harness requires one transaction per block and trusts its local node.
It proves local inclusion only. It does not establish Arbitrum finality,
live Mesh interop or GPU delivery. JSON lines are internal test plumbing.
The separate guard test below checks the kit payment header.

## Cross-language check

From this directory run
`uv run --no-project --with eth-account==0.14.0 python bel_external.py`.
The [Python buyer](bel_external.py) computes the ABI nonce and signs without
sharing its key with Node. Node independently checks the signature, submits
from a new merchant account, verifies the receipt again by hash and submits
a replay that must revert. In the [sample](bel-external-evidence.json) the
merchant paid 172797 local gas. The buyer spent 7 BEL. The merchant, issuer,
acquirer and treasury received 6825000, 105000, 35000 and 35000 base units.

## Shared purchase adapter check

[bel_guard.py](bel_guard.py) uses the pinned kit loader in mesh-purchase.
It imports the unchanged signing codec and guard, then submits to the local
Anvil merchant adapter. From this directory run

```sh
uv run --no-project --with web3==8.0.0 --with fastapi --with httpx \
  --with python-dotenv --with cryptography python bel_guard.py
```

This exercises José's unchanged guard.py and config.py against in-process
FastAPI requests. The guard issues a 402 challenge and accepts a retry
carrying the kit's Payment-Signature codec. The adapter
binds the call ID, payer and price to one approved order before submission.
The guard's direct path passes price into its verifier and does not forward
the request call ID. The negative control supplies a valid signature for a
different order and requires rejection before any payment. The relayer config
string is a local marker. The real synthetic merchant signer stays inside Node.
The [sample](bel-guard-evidence.json) matches the purchase runner's 100 BEL
case with zero issuer. The merchant received 99 BEL and paid 147246 gas.
The acquirer and treasury each received 0.5 BEL. This check exercises the
settlement boundary independently of the purchase runner's PyEVM backend.
The test does not invoke inference or a live service.
