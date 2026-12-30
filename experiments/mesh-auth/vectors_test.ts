import assert from "node:assert/strict";
import expected from "./vector.json" with { type: "json" };
import { vectors } from "./vectors.ts";

Deno.test("synthetic direct Workloop peer and two-hop delegation match pinned Mesh bytes", async () => {
  assert.deepEqual(await vectors(), expected);
});
