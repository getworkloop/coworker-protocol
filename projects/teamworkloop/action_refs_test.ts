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

Deno.test("watch actions translate only the branch and reject raw IDs", () => {
  const folder = Deno.makeTempDirSync();
  try {
    using refs = UuidRefs.open(folder);
    const address = "@notifications--register--watch";
    const conversation_ref = refs.ref("conversations", 42);
    const fields = { request_id: "42", instruction: "Review 42" };
    assert.deepEqual(
      actionInput(refs, "alice", [address, { conversation_ref, ...fields }]),
      [address, { conversation: 42, ...fields }],
    );
    assert.equal(
      actionInput(refs, "alice", [address, { conversation: 42, ...fields }]),
      undefined,
    );
    assert.deepEqual(
      actionOutput(refs, "alice", ["@notifications--list--watches", {}], [200, [
        ["watches", [["42", 42, "Review 42"]]],
      ]]),
      [200, [["watches", [["42", conversation_ref, "Review 42"]]]]],
    );
  } finally {
    Deno.removeSync(folder, { recursive: true });
  }
});
