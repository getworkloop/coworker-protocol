// Public synthetic keys for this local fixture ONLY. No human identity or payment key.
import { Wallet } from "npm:ethers@6.18.0";
import { authorize, issue } from "./mesh.ts";
const root = new Wallet("0x" + "ab".repeat(32)), audience = "mesh.local";
const leaf = Deno.args[0] === "delegated" ? Wallet.createRandom() : root;
const chain = leaf === root ? [] : [
  await issue(
    root,
    leaf.address,
    audience,
    "local-peer",
    Math.floor(Date.now() / 1000) + 300,
  ),
];
const headers = [];
for (let i = 0; i < 8; i++) {
  headers.push(await authorize(leaf, chain, audience));
}
console.log(
  JSON.stringify({ root: root.address, leaf: leaf.address, headers }),
);
