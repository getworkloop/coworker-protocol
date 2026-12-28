import assert from "node:assert/strict";
import { parseGraphRef } from "./graph_ref.ts";

Deno.test("aliases resolve within the bound graph and checkpoints stay explicit", () => {
  const g = "cwp://01940000-0000-7000-8000-000000000001";
  const suffix = "/messages/01940000-0000-7000-8000-000000000003";
  const canonical = parseGraphRef(g + suffix, g);
  assert(canonical);
  assert.deepEqual(parseGraphRef("~@" + suffix, g), canonical);
  assert.deepEqual(
    parseGraphRef("~engineering" + suffix, g, "engineering"),
    canonical,
  );
  assert.deepEqual(parseGraphRef(g + "@123" + suffix, g), {
    ...canonical,
    checkpoint: "123",
  });
  for (
    const invalid of [
      "~engineering",
      "~@123",
      g + "@123@456",
      g.slice(0, -1) + "2",
      g + "?q=1",
      g + "#part",
    ]
  ) assert.equal(parseGraphRef(invalid + suffix, g), undefined);
});
