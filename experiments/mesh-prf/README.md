# Passkey-unlocked Mesh signer

This offline interoperability test runs the signer inside a real Chromium page.
The browser evaluates the WebAuthn PRF extension. Playwright configures a
virtual internal CTAP 2.1 authenticator via CDP with simulated presence and
user verification (UV). No JS PRF stub, physical device, biometric check,
wallet extension, RPC endpoint, purchase service or Workloop issuer is involved.

## Reproduce

From this directory, use Node 26, npm, uv, a local Chromium headless shell
and the original archive at `~/Downloads/mesh-interop-dev-kit.zip`.
Offline caches must contain the locked npm packages and uv dependencies
eth-account 0.14.0 and pydantic 2.14.4 with their dependencies. Use the
following macOS arm64 path or set CHROME to your equivalent executable.

```sh
npm ci --offline --ignore-scripts --no-audit --no-fund
export CHROME="$HOME/Library/Caches/ms-playwright/chromium_headless_shell-1223/chrome-headless-shell-mac-arm64/chrome-headless-shell"
node test.js
```

The runner serves only static files on IPv4 loopback port 53871 and closes
the ephemeral browser and server on exit. Keep browser tracing and protocol
debug logging off. The verifier fixture checks the SHA-256 of the exact
modules/mesh/src/mesh/wallet_auth.py member before loading its unedited Python
source in a subprocess. Only use the known reviewed archive. Python receives
the public address and signed bearer tokens via stdin. It generates a fresh
synthetic peer in memory and returns a public certificate and test results.
Tokens are sensitive even though they contain no private key.

## Observed results

Chromium 148.0.7778.96, Node 26.12.0, Playwright Core 1.66.0 and ethers
6.18.0 passed. Fresh keys make addresses different on every run.

- Enrollment and page reload preserved a single localStorage record.
- Jose's verify_delegation_chain recovered
  `0x0e4698bc800F8f18cc6cFC494399B5705b7DC873` as the direct trusted signer
  and again as a depth-one delegate of
  `0xeA248731Dc94374e5928f485cbb2b181dBA569d2`. Both rejected unrelated roots.
- Substituting a second credential ID or changing the GCM tag failed
  authenticated decryption. Failed UV, PRF-disabled registration and an
  assertion without PRF results all failed closed.
- Copying the record to 127.0.0.1 instead of localhost blocked both signing
  and enrollment before WebAuthn. This tests the client's exact origin guard.

## Boundaries

The passkey gates each use. Registration and assertions require UV and check
presence and UV flags. A fresh assertion supplies 32 PRF bytes for Web Crypto
HKDF-SHA-256 with a random salt and versioned, origin-specific context.
A nonextractable AES-256-GCM key wraps a separately random 32-byte secp256k1
secret. Storage contains ciphertext with tag, IV, salt, credential ID and
signer address. Associated data binds context and metadata. There is no
fallback or cached unlock. The test never exports authenticator credentials.

After reload, ethers signs MoldableMeshAuth v1 MeshRequestAuth for chain ID
421614 and the pinned localhost audience. SHA-256 covers the compact sorted
chain JSON. The serializer targets the fixture's flat Unicode certificates only.
The verifier checks signatures and trust offline. This does not demonstrate
membership, transaction authorization or replay protection. The signed fields
exclude HTTP method, path and body. A service would need nonce tracking and
appropriate authorization. Direct trust here is explicitly seeded by the test.

Only the tested browser and virtual authenticator combination is established.
Other deployments need a secure context, compatible browser byte conversion
APIs, Web Crypto and a passkey provider supporting PRF with UV. Test real
devices, synced credentials and restoration separately. The page trusts the
browser and authenticator locally. There is no server-side passkey attestation
or assertion verification. Mesh sees an ordinary EIP-712 signature and cannot
tell whether UV occurred.

The decrypted key reaches JavaScript. XSS, malicious dependencies, extensions
or compromised code at the origin can steal it during use or change what is
signed. Buffer clearing cannot erase all ethers strings or runtime copies.
Use a dedicated trusted origin and audited assets. The test CSP alone cannot
protect against a malicious application. UV does not confirm request contents.

Loss of either the encrypted record or the matching PRF-capable passkey
loses access. Passkey sync alone does not restore localStorage. RP ID scope
and origin binding impede migration after domain loss. No backup, recovery,
rotation or unattended signing is implemented. Plan independent recovery or
peer reauthorization before relying on this identity.
