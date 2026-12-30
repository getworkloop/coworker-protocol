// Optional local check. Ignore kit account data and never echo bearer values.
import { verifyTypedData } from "npm:ethers@6.18.0";
import { authorize, type Cert, issue, type TypedSigner } from "./mesh.ts";

function check(ok: boolean) {
  if (!ok) throw Error("Mesh kit vector mismatch");
}

// Verify the supplied signature against the typed message the client would sign.
function verifier(address: string, signature: string): TypedSigner {
  return {
    getAddress: async () => address,
    signTypedData: async (domain, types, value) => {
      check(verifyTypedData(domain, types, value, signature) === address);
      return signature;
    },
  };
}

const { vectors } = JSON.parse(await new Response(Deno.stdin.readable).text());
for (
  const [depth, name] of [
    "1_eip712_direct_peer_auth",
    "2_eip712_delegated_1hop_auth",
    "3_eip712_delegated_2hop_auth",
  ].entries()
) {
  const { decoded_payload: p, authorization_header, trusted_roots } =
    vectors[name];
  const chain: Cert[] = [];
  for (const c of p.chain) {
    chain.push(
      await issue(
        verifier(c.issuer, c.signature),
        c.subject,
        c.audience,
        c.label,
        c.exp,
        c.chain_id,
        c.nonce,
      ),
    );
  }
  check(
    chain.length === depth &&
      trusted_roots.includes(chain[0]?.issuer ?? p.signer),
  );
  const actual = await authorize(
    verifier(p.signer, p.signature),
    chain,
    p.audience,
    p.chain_id,
    p.timestamp,
    p.nonce,
  );
  check(actual === authorization_header);
  console.log("PASS kit bearer depth", depth);
}
