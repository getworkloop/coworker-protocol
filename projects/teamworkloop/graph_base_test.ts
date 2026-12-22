import { strict as assert } from "node:assert";
import { graphBase } from "./graph_base.ts";

Deno.test("room name persists and cannot silently change", async () => {
  const folder = await Deno.makeTempDir();
  try {
    assert.equal(graphBase(folder), undefined);
    for (
      const value of [
        "cwp-https://com.example/graphs/g7",
        "cwp://com.example:443/graphs/g7",
        "cwp://com.example/graphs/..",
      ]
    ) {
      assert.throws(() => graphBase(folder, value), /Expected/);
    }
    const base = "cwp://com.example/graphs/g7";
    assert.equal(graphBase(folder, base), base);
    assert.equal(graphBase(folder), base);
    assert.throws(() => graphBase(folder, base + "2"), /differs/);
    assert.equal(graphBase(folder, base), base);
  } finally {
    await Deno.remove(folder, { recursive: true });
  }
});
