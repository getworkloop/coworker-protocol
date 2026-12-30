import { getBytes, hexlify, Wallet } from "./ethers.js";

const origin = "http://localhost:53871";
const rpId = "localhost";
const slot = "mesh-v1";
const utf8 = (s) => new TextEncoder().encode(s);
const random = (n) => crypto.getRandomValues(new Uint8Array(n));
const { subtle } = crypto;
const context = "mesh/eip712/wrap/v1/" + origin;

function guard() {
  if (!isSecureContext || location.origin !== origin || self !== top) {
    throw Error("Unauthorized origin");
  }
}

function check(credential, data, challenge, type) {
  const client = JSON.parse(
    new TextDecoder().decode(credential.response.clientDataJSON),
  );
  if (
    client.origin !== origin || client.type !== type || client.crossOrigin ||
    client.challenge !==
      challenge.toBase64({ alphabet: "base64url", omitPadding: true }) ||
    (new Uint8Array(data)[32] & 5) !== 5
  ) {
    throw Error("Expected presence and verification");
  }
}

export async function register() {
  guard();
  const challenge = random(32);
  const credential = await navigator.credentials.create({
    publicKey: {
      challenge,
      rp: { id: rpId, name: "Synthetic Mesh" },
      user: {
        id: random(32),
        name: "fixture",
        displayName: "Synthetic signer",
      },
      pubKeyCredParams: [{ type: "public-key", alg: -7 }],
      authenticatorSelection: {
        userVerification: "required",
        residentKey: "preferred",
      },
      extensions: { prf: {} },
      timeout: 10000,
    },
  });
  check(
    credential,
    credential.response.getAuthenticatorData(),
    challenge,
    "webauthn.create",
  );
  if (credential.getClientExtensionResults().prf?.enabled !== true) {
    throw Error("PRF unavailable");
  }
  return hexlify(new Uint8Array(credential.rawId));
}

async function wrappingKey({ id, salt }) {
  guard();
  const challenge = random(32);
  const credential = await navigator.credentials.get({
    publicKey: {
      challenge,
      rpId,
      userVerification: "required",
      timeout: 10000,
      allowCredentials: [{ type: "public-key", id: getBytes(id) }],
      extensions: {
        prf: { eval: { first: await subtle.digest("SHA-256", utf8(context)) } },
      },
    },
  });
  check(
    credential,
    credential.response.authenticatorData,
    challenge,
    "webauthn.get",
  );
  if (hexlify(new Uint8Array(credential.rawId)) !== id) {
    throw Error("Wrong credential");
  }
  const result = credential.getClientExtensionResults().prf?.results?.first;
  if (result?.byteLength !== 32) throw Error("Missing PRF output");
  try {
    const material = await subtle.importKey("raw", result, "HKDF", false, [
      "deriveKey",
    ]);
    return await subtle.deriveKey(
      {
        name: "HKDF",
        hash: "SHA-256",
        salt: getBytes(salt),
        info: utf8(context),
      },
      material,
      { name: "AES-GCM", length: 256 },
      false,
      ["encrypt", "decrypt"],
    );
  } finally {
    new Uint8Array(result).fill(0);
  }
}

function params({ id, salt, iv, address }) {
  return {
    name: "AES-GCM",
    iv: getBytes(iv),
    additionalData: utf8(JSON.stringify([context, id, salt, address])),
  };
}

export async function enroll() {
  guard();
  if (localStorage.getItem(slot) !== null) throw Error("Already enrolled");
  const record = {
    id: await register(),
    salt: hexlify(random(32)),
    iv: hexlify(random(12)),
  };
  const key = await wrappingKey(record);
  const secret = random(32);
  try {
    record.address = new Wallet(hexlify(secret)).address;
    record.box = hexlify(
      new Uint8Array(await subtle.encrypt(params(record), key, secret)),
    );
    localStorage.setItem(slot, JSON.stringify(record));
    return record.address;
  } finally {
    secret.fill(0);
  }
}

// Fixture certificates are flat objects with Unicode strings and safe integers.
export async function sign(chain = []) {
  guard();
  const record = JSON.parse(localStorage.getItem(slot));
  const key = await wrappingKey(record);
  const secret = new Uint8Array(
    await subtle.decrypt(params(record), key, getBytes(record.box)),
  );
  try {
    const wallet = new Wallet(hexlify(secret));
    if (wallet.address !== record.address) throw Error("Signer mismatch");
    const canonical = JSON.stringify(
      chain.map((cert) =>
        Object.fromEntries(Object.keys(cert).sort().map((k) => [k, cert[k]]))
      ),
    ).replace(/[\u007f-\uffff]/g, (c) =>
      "\\u" + c.charCodeAt(0).toString(16).padStart(4, "0")
    );
    const chainHash = hexlify(
      new Uint8Array(await subtle.digest("SHA-256", utf8(canonical))),
    );
    const fields = {
      signer: wallet.address,
      audience: origin,
      timestamp: Math.floor(Date.now() / 1000),
      nonce: hexlify(random(32)),
    };
    const chain_id = 421614;
    const signature = await wallet.signTypedData(
      { name: "MoldableMeshAuth", version: "1", chainId: chain_id },
      {
        MeshRequestAuth: [
          { name: "signer", type: "address" },
          { name: "audience", type: "string" },
          { name: "chainHash", type: "bytes32" },
          { name: "timestamp", type: "uint64" },
          { name: "nonce", type: "bytes32" },
        ],
      },
      { ...fields, chainHash },
    );
    return "eip712." +
      utf8(JSON.stringify({ ...fields, chain_id, signature, chain }))
        .toBase64({ alphabet: "base64url", omitPadding: true });
  } finally {
    secret.fill(0);
  }
}
