# Mesh bearer interoperability

These are public deterministic test identities. Never fund them or send
these headers to a service. The direct Workloop peer signs with an empty
chain. The second vector delegates through a person to an assistant.
Neither signature grants resource access or permission to spend.

## Standalone CI

From this directory, use Deno 2.9.8 with the committed lockfile.

```sh
deno test --frozen --allow-env=WS_NO_BUFFER_UTIL,WS_NO_UTF_8_VALIDATE vectors_test.ts
```

## Optional local reference check

With the trusted reference archive in Downloads, independently reproduce
the signatures and check seven negative cases against its pinned Python
wallet module. This step is offline after caching dependencies.

```sh
uv run --offline --no-project --with eth-account==0.14.0 --with pydantic==2.14.4 python -B verify.py
```

This checks fixture bytes and verifier behavior only. No live Mesh peer
or production issuer was contacted.

## Optional development kit vectors

To check the supplied direct, one-hop and two-hop vectors, run from this
directory after caching dependencies with the standalone test. The verifier
recovers the signer for every typed message and compares the complete
authorization header byte for byte. It does not use the kit account keys.

```sh
unzip -p "$HOME/Downloads/mesh-interop-dev-kit.zip" '*/vectors/golden-vectors.json' |
  deno run --cached-only --allow-env=WS_NO_BUFFER_UTIL,WS_NO_UTF_8_VALIDATE --frozen kit_vectors.ts
```
