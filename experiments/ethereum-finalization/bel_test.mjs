import { test } from "node:test";
import assert from "node:assert/strict";
import { id, ZeroAddress } from "ethers";
import { units, withBel } from "./bel.mjs";
test("unchanged BEL and BelSplitter on local Osaka", () =>
  withBel(
    async ({ meta, sign, settle, verify, encode, submit, split, rpc }) => {
      const { issuer, acquirer } = meta;
      console.log(meta.deployments);
      for (
        const v of [true, 0, -1, 1.2, "1.2", "2e3", Number.MAX_SAFE_INTEGER + 1]
      ) assert.throws(() => units(v));
      for (
        const [i, a] of [[issuer, acquirer], [ZeroAddress, ZeroAddress], [
          issuer,
          issuer,
        ], [ZeroAddress, acquirer]]
      ) {
        const q = await sign({
          callId: id("inference/" + i + "/" + a),
          bells: 7,
          issuer: i,
          acquirer: a,
        });
        const input = await encode(q);
        const fields = [...split.interface.decodeFunctionData("settle", input)];
        for (
          const [index, value] of [
            [0, id("wrong")],
            [2, issuer],
            [3, i === issuer ? ZeroAddress : issuer],
            [4, a === acquirer ? ZeroAddress : acquirer],
            [5, 7000001n],
          ]
        ) {
          const bad = fields.slice();
          bad[index] = value;
          assert.equal(
            (await submit(split.interface.encodeFunctionData("settle", bad)))
              .status,
            "0x0",
          );
        }
        const r = await settle(q);
        assert.deepEqual(await verify(q, r.txHash), r);
        console.log(
          JSON.stringify(r, (_, v) => typeof v === "bigint" ? String(v) : v),
        );
        assert.equal((await submit(input)).status, "0x0");
        await assert.rejects(verify({ ...q, bells: 8 }, r.txHash));
        await assert.rejects(verify(q, meta.deployments[0].tx));
      }
      const now = Number(
        (await rpc("eth_getBlockByNumber", "latest", false)).timestamp,
      );
      for (
        const [validAfter, validBefore] of [[0, now - 1], [
          now + 100,
          now + 200,
        ]]
      ) {
        const auth = await sign({
          callId: id("time"),
          bells: "5",
          validAfter,
          validBefore,
        });
        assert.equal((await submit(await encode(auth))).status, "0x0");
      }
    },
  ));
