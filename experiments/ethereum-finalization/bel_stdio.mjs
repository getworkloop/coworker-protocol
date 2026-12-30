import { createInterface } from "node:readline";
import { withBel } from "./bel.mjs";
const output = (data) =>
  console.log(
    JSON.stringify(data, (_, v) => typeof v === "bigint" ? String(v) : v),
  );
await withBel(async ({ meta, sign, settle, verify, encode }) => {
  output(meta);
  for await (const line of createInterface({ input: process.stdin })) {
    try {
      const q = JSON.parse(line);
      switch (q.op) {
        case "sign":
          output(await sign(q));
          break;
        case "check":
          await encode(q.auth);
          output({ valid: true });
          break;
        case "settle":
          output(await settle(q.auth));
          break;
        case "verify":
          output(await verify(q.auth, q.txHash));
          break;
        case "close":
          return;
        default:
          throw Error("unknown operation");
      }
    } catch (e) {
      output({ error: e.shortMessage ?? e.message });
    }
  }
}, { buyer: process.argv[2], zip: process.argv[3] });
