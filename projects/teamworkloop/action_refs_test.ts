import assert from "node:assert/strict";
import { actionInput, actionOutput } from "./action_refs.ts";
import { UuidRefs } from "./uuid_refs.ts";

Deno.test("two owners can reuse a schedule key without sharing its ref", () => {
  const folder = Deno.makeTempDirSync();
  try {
    using refs = UuidRefs.open(folder);
    const receipt = (user: string) => {
      const [, rows] = actionOutput(refs, user, [
        "@scheduler--create--schedule",
        {},
      ], [200, [["id", "chat:42"]]]);
      return Object.fromEntries(rows as [string, string][]).schedule_ref;
    };
    const alice = receipt("alice");
    assert.notEqual(alice, receipt("bob"));
    const cancel = "@scheduler--cancel--schedule";
    assert.equal(
      actionInput(refs, "bob", [cancel, { schedule_ref: alice }]),
      undefined,
    );
    assert.deepEqual(
      actionInput(refs, "alice", [cancel, { schedule_ref: alice }]),
      [cancel, { id: "chat:42" }],
    );
  } finally {
    Deno.removeSync(folder, { recursive: true });
  }
});
