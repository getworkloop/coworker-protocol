// Signer capability only. No private key or WebAuthn payload crosses this API.
import { Buffer } from "node:buffer";
import {
  getAddress,
  hexlify,
  randomBytes,
  sha256,
  type Signer,
  ZeroAddress,
} from "npm:ethers@6.18.0";

export type TypedSigner = Pick<Signer, "getAddress" | "signTypedData">;
export type Cert = {
  issuer: string;
  subject: string;
  label: string;
  audience: string;
  chain_id: number;
  exp: number;
  nonce: string;
  signature: string;
};
const fields = (...pairs: string[]) =>
  pairs.map((pair) => {
    const [name, type] = pair.split(":");
    return { name, type };
  });
const delegation = {
  MeshDelegation: fields(
    "issuer:address",
    "subject:address",
    "label:string",
    "audience:string",
    "exp:uint64",
    "nonce:bytes32",
  ),
};
const request = {
  MeshRequestAuth: fields(
    "signer:address",
    "audience:string",
    "chainHash:bytes32",
    "timestamp:uint64",
    "nonce:bytes32",
  ),
};
function address(input: string) {
  const a = getAddress(input);
  if (a === ZeroAddress) throw Error("Zero wallet");
  return a;
}
function audienceFor(value: string) {
  const clean = value.trim().replace(/\/+$/, "");
  if (!clean) throw Error("Missing audience");
  return clean;
}
function uint(n: number) {
  if (!Number.isSafeInteger(n) || n < 0) throw Error("Invalid integer");
  return n;
}
const domain = (chainId: number) => ({
  name: "MoldableMeshAuth",
  version: "1",
  chainId: uint(chainId),
});
const fresh = () => hexlify(randomBytes(32));
// Match Python json.dumps(sort_keys=True,separators=(",",":"),ensure_ascii=True)
// on the protocol's ASCII field names and integer/string values.
function canonical(value: unknown) {
  return Buffer.from(
    JSON.stringify(
      value,
      (_, v) =>
        v && typeof v === "object" && !Array.isArray(v)
          ? Object.fromEntries(Object.keys(v).sort().map((k) => [k, v[k]]))
          : v,
    )
      .replace(
        /[\u007f-\uffff]/g,
        (c) => "\\u" + c.charCodeAt(0).toString(16).padStart(4, "0"),
      ),
  );
}
export async function issue(
  issuer: TypedSigner,
  subject: string,
  audience: string,
  label: string,
  exp: number,
  chainId = 421614,
  nonce = fresh(),
): Promise<Cert> {
  const message = {
    issuer: address(await issuer.getAddress()),
    subject: address(subject),
    label: label.trim(),
    audience: audienceFor(audience),
    exp: uint(exp),
    nonce,
  };
  const signature = await issuer.signTypedData(
    domain(chainId),
    delegation,
    message,
  );
  return { ...message, chain_id: chainId, signature };
}
export async function authorize(
  signer: TypedSigner,
  certs: Cert[],
  audience: string,
  chainId = 421614,
  timestamp = Math.floor(Date.now() / 1000),
  nonce = fresh(),
) {
  const chain = structuredClone(certs);
  const leaf = address(await signer.getAddress());
  const aud = audienceFor(audience);
  if (chain.length > 4) throw Error("Delegation too deep");
  for (const [i, c] of chain.entries()) {
    if (
      c.subject !== (chain[i + 1]?.issuer ?? leaf) || c.chain_id !== chainId ||
      c.audience !== aud || c.exp <= timestamp
    ) throw Error("Incompatible delegation");
  }
  const message = {
    signer: leaf,
    audience: aud,
    chainHash: sha256(canonical(chain)),
    timestamp: uint(timestamp),
    nonce,
  };
  const signature = await signer.signTypedData(
    domain(chainId),
    request,
    message,
  );
  const payload = {
    signer: leaf,
    audience: aud,
    chain_id: chainId,
    timestamp,
    nonce,
    signature,
    chain,
  };
  return "Bearer eip712." + canonical(payload).toString("base64url");
}
