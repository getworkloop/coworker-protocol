import { strict as assert } from "node:assert";
import { releaseDetails } from "./status.ts";

Deno.test("report standard and patched builds without requiring a manifest", () => {
  const root = Deno.makeTempDirSync();
  try {
    const file = root + "/graph-release.json";
    assert.equal(releaseDetails(root), undefined);
    for (const text of ["{", "{}", "x".repeat(4097)]) {
      Deno.writeTextFileSync(file, text);
      assert.equal(releaseDetails(root), undefined);
    }
    for (const patches of [{}, { "graph9.patch": "a".repeat(64) }]) {
      const build = {
        commit: "1".repeat(40),
        built: new Date().toISOString(),
        binarySha256: "b".repeat(64),
        cwrSha256: "c".repeat(64),
        patches,
      };
      Deno.writeTextFileSync(file, JSON.stringify(build));
      assert.deepEqual(releaseDetails(root), build);
    }
  } finally {
    Deno.removeSync(root, { recursive: true });
  }
});
