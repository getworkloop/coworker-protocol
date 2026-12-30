// Only the encrypted export crosses this pipe. Identity and payment wallets stay outside.
import { makeRecovery } from "./recovery_fixture.ts";
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
const method = Deno.args[0];
assert(method === "kit" || method === "guardians");
const backup = makeRecovery(method);
try {
  const input = await new Response(Deno.stdin.readable).text();
  const digest = (...fields: string[]) =>
    createHash("sha256").update(JSON.stringify(fields)).digest("hex");
  const prev = digest(crypto.randomUUID());
  const id = "genesis:" + prev;
  backup.seal(id, input);
  const old = backup.oldSession();
  backup.outage();
  assert.throws(old);
  const next = digest("local-fixture", id, prev, crypto.randomUUID());
  // Local challenge and head stand in for the independently tested chain.
  const challenge = "0x" + digest(id, prev, next);
  assert.throws(() => backup.workloopVote(challenge));
  const proof = backup.approve(id, prev, next, challenge);
  const seconds = method === "kit" ? 90 : 86400;
  backup.advance(seconds);
  backup.verify(backup.policy, id, prev, next, proof, challenge);
  console.log(
    JSON.stringify({ seconds, sealed: backup.restore(id, proof, next) }),
  );
  assert.throws(() => backup.restore(id, proof, next));
} finally {
  backup.close();
}
