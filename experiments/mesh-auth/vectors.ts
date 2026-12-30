import { id, Wallet } from "npm:ethers@6.18.0";
import { authorize, issue } from "./mesh.ts";
// Public deterministic test values only. Never fund these addresses.
const wallet = (name: string) =>
  new Wallet(id("synthetic-mesh-test-only/" + name));
export async function vectors() {
  const [peer, person, assistant, payer] = [
    "peer",
    "person",
    "assistant",
    "payer",
  ].map(wallet);
  const audience = "https://mesh.test/m/workloop";
  const timestamp = 1800000000, chainId = 421614;
  const first = await issue(
    peer,
    person.address,
    audience + "/",
    "person@workloop.test",
    timestamp + 900,
    chainId,
    id("first"),
  );
  const second = await issue(
    person,
    assistant.address,
    audience,
    "résumé 🤖",
    timestamp + 120,
    chainId,
    id("second"),
  );
  const chain = [first, second];
  const header = await authorize(
    assistant,
    chain,
    audience,
    chainId,
    timestamp,
    id("request"),
  );
  return {
    peer: peer.address,
    person: person.address,
    assistant: assistant.address,
    payer: payer.address,
    audience,
    timestamp,
    chainId,
    chain,
    header,
    direct: await authorize(
      peer,
      [],
      audience,
      chainId,
      timestamp,
      id("direct"),
    ),
  };
}
if (import.meta.main) console.log(JSON.stringify(await vectors(), null, 2));
