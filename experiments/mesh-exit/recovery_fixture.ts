// Local synthetic devices. The independent backup operator holds the data
// key. The offline kit and guardian devices hold *only* recovery authority.
import { Buffer } from "node:buffer";
import {
  createCipheriv,
  createDecipheriv,
  createHash,
  randomBytes,
} from "node:crypto";
import { recoverAddress, Wallet } from "npm:ethers@6.18.0";

export type Method = "kit" | "guardians";
export type Policy = {
  guardians: string[];
  kit: string;
  quorum: number;
  delay: number;
};
export type Proof = {
  id: string;
  prev: string;
  next: string;
  challenge: string;
  method: Method;
  approvals: string[];
};
const day = 86400;
function check(ok: unknown): asserts ok {
  if (!ok) throw Error("Recovery denied");
}
const fingerprint = (proof: Proof) =>
  createHash("sha256").update(
    JSON.stringify([
      proof.id,
      proof.prev,
      proof.next,
      proof.challenge,
      proof.method,
      proof.approvals,
    ]),
  ).digest("hex");
function device() {
  const key = new Wallet("0x" + randomBytes(32).toString("hex"));
  return {
    address: key.address,
    sign: (challenge: string) => key.signingKey.sign(challenge).serialized,
  };
}

// Public prior-policy verification. Recompute challenge with the pinned
// chain adapter from the exact event, independently of the proof.
export function signatures(
  policy: Policy,
  id: string,
  prev: string,
  next: string,
  proof: Proof,
  challenge: string,
) {
  check(
    id === proof.id && prev === proof.prev && next === proof.next &&
      prev !== next && proof.challenge === challenge &&
      /^0x[0-9a-fA-F]{64}$/.test(challenge),
  );
  check(
    policy.guardians.length === 4 && policy.quorum === 3 &&
      policy.delay === day &&
      new Set([...policy.guardians, policy.kit].map((s) => s.toLowerCase()))
          .size === 5,
  );
  const seats = new Set(
    proof.approvals.map((sig) => recoverAddress(challenge, sig)),
  );
  check(seats.size === proof.approvals.length);
  if (proof.method === "kit") check(seats.size === 1 && seats.has(policy.kit));
  else {check(
      proof.method === "guardians" && seats.size === policy.quorum &&
        [...seats].every((a) => policy.guardians.includes(a)),
    );}
}

export function makeRecovery(method: Method = "guardians") {
  const dir = Deno.makeTempDirSync({ prefix: "independent-replica-" });
  const locator = randomBytes(32).toString("hex");
  const path = dir + "/" + locator;
  const dataKey = randomBytes(32);
  let sponsor: ReturnType<typeof device> | undefined = device();
  // Exercise each loss scenario without retaining the alternate signers.
  let kit: ReturnType<typeof device> | undefined = device();
  let contacts = Array.from({ length: 3 }, device);
  const pinned: Policy = {
    guardians: [...contacts.map((c) => c.address), sponsor.address],
    kit: kit.address,
    quorum: 3,
    delay: day,
  };
  if (method === "kit") contacts = [];
  else kit = undefined;
  let owner = "", now = 0, closed = false, consumed = false;
  let source: string | undefined;
  const times = new Map<string, number>();
  function seal(id: string, plaintext: string) {
    check(!closed && sponsor && !owner && id);
    owner = id;
    source = plaintext;
    const iv = randomBytes(12);
    const cipher = createCipheriv("aes-256-gcm", dataKey, iv);
    cipher.setAAD(
      Buffer.from(JSON.stringify(["personal-replica-v1", id, locator])),
    );
    const bytes = Buffer.concat([
      iv,
      cipher.update(plaintext, "utf8"),
      cipher.final(),
      cipher.getAuthTag(),
    ]);
    Deno.writeFileSync(path, bytes, { createNew: true, mode: 0o600 });
  }
  function oldSession() {
    check(source !== undefined && sponsor && !closed);
    return () => {
      check(source !== undefined && sponsor && !closed);
      return source;
    };
  }
  function outage() {
    check(owner && sponsor && !closed);
    sponsor = undefined;
    source = undefined;
  }
  function workloopVote(challenge: string) {
    check(sponsor && !closed);
    return sponsor.sign(challenge);
  }
  function approve(
    id: string,
    prev: string,
    next: string,
    challenge: string,
    count = 3,
  ): Proof {
    check(
      owner === id && !sponsor && !consumed && !closed && prev && next &&
        next !== prev,
    );
    check(Number.isInteger(count) && count >= 0 && count <= 3);
    const approvals = kit
      ? (count ? [kit.sign(challenge)] : [])
      : contacts.slice(0, count).map((k) => k.sign(challenge));
    const proof = { id, prev, next, challenge, method, approvals };
    const key = fingerprint(proof);
    if (!times.has(key)) times.set(key, now);
    return proof;
  }
  function advance(seconds: number) {
    check(Number.isSafeInteger(seconds) && seconds >= 0);
    now += seconds;
  }
  function verify(
    policy: Policy,
    id: string,
    prev: string,
    next: string,
    proof: Proof,
    challenge: string,
  ) {
    check(
      !sponsor && !closed && !consumed && owner === id &&
        method === proof.method,
    );
    signatures(policy, id, prev, next, proof, challenge);
    signatures(pinned, id, prev, next, proof, challenge);
    const at = times.get(fingerprint(proof));
    check(
      at !== undefined && now < at + 3 * day &&
        (proof.method === "kit" || now >= at + pinned.delay),
    );
    return true;
  }
  // Host-only. finalizedHead must be freshly read from the pinned finalizer.
  function restore(id: string, proof: Proof, finalizedHead: string) {
    check(proof.next === finalizedHead);
    verify(pinned, id, proof.prev, finalizedHead, proof, proof.challenge);
    const bytes = Buffer.from(Deno.readFileSync(path));
    const decipher = createDecipheriv(
      "aes-256-gcm",
      dataKey,
      bytes.subarray(0, 12),
    );
    decipher.setAAD(
      Buffer.from(JSON.stringify(["personal-replica-v1", id, locator])),
    );
    decipher.setAuthTag(bytes.subarray(-16));
    const data = Buffer.concat([
      decipher.update(bytes.subarray(12, -16)),
      decipher.final(),
    ]).toString("utf8");
    consumed = true;
    kit = undefined;
    contacts = [];
    times.clear();
    return data;
  }
  function close() {
    if (closed) return;
    closed = true;
    sponsor = undefined;
    source = undefined;
    kit = undefined;
    contacts = [];
    times.clear();
    dataKey.fill(0);
    Deno.removeSync(dir, { recursive: true });
  }
  return {
    policy: structuredClone(pinned),
    seal,
    oldSession,
    outage,
    workloopVote,
    approve,
    advance,
    verify,
    restore,
    close,
  };
}
