import assert from "node:assert/strict";
import { startTestRoom } from "./test_room.ts";
import { validBullets } from "./intent.ts";

const root = Deno.makeTempDirSync();
const outcome = {
  section: "Desired outcome",
  text: "Find the **source**.",
} as const;
const constraint = {
  section: "Constraints",
  text: "Respect visibility.",
} as const;
assert(!validBullets([[0, "Other", "x"]]));
assert(!validBullets([[0, "Context", " "]]));
assert(!validBullets([[0, "Purpose", "x".repeat(16385)]]));
try {
  let pair = await startTestRoom(root);
  let citation, branchId;
  try {
    const parent = pair.a.conversations[0];
    const peer = pair.b.conversations[0];
    const conversation = parent.ref[2];
    const branch = await pair.a.createConversation("Inspect", conversation);
    branchId = branch.ref[2];
    assert.deepEqual(await parent.readIntent(), {
      conversation,
      revision: 0,
      editor: "",
      bullets: [],
    });
    const first = await parent.setIntent([outcome, constraint], 0);
    assert.deepEqual(first.bullets, [{ id: 1, ...outcome }, {
      id: 2,
      ...constraint,
    }]);
    assert.equal(first.editor, "randall");
    const grant = {
      conversation: branchId,
      grant: "inspect",
      intent: {
        conversation,
        revision: first.revision,
        bullet: first.bullets[0].id,
      },
    };
    citation = grant.intent;
    for (
      const invalid of [{ conversation: 0 }, { revision: -1 }, { bullet: 1.5 }]
    ) {
      await assert.rejects(
        branch.resolveIntent({ ...citation, ...invalid }),
        /Invalid intent citation/,
      );
    }
    assert.deepEqual(await branch.resolveIntent(citation), first.bullets[0]);
    await assert.rejects(peer.setIntent([], 0), /stale/);
    await assert.rejects(
      parent.setIntent([first.bullets[0], first.bullets[0]], first.revision),
      /Invalid/,
    );
    await assert.rejects(branch.readIntent(first.revision), /unavailable/);
    await assert.rejects(
      branch.resolveIntent({ ...citation, bullet: 3 }),
      /Unavailable/,
    );
    const changed = await peer.setIntent([first.bullets[1], {
      ...first.bullets[0],
      text: "Changed",
    }], first.revision);
    assert.deepEqual(changed.bullets.map((b) => b.id), [2, 1]);
    const cleared = await parent.setIntent([], changed.revision);
    assert.deepEqual(cleared.bullets, []);
    await assert.rejects(
      parent.setIntent(first.bullets, cleared.revision),
      /unknown-bullet/,
    );
    const replaced = await parent.setIntent([constraint], cleared.revision);
    const appended = await parent.setIntent(
      [...replaced.bullets, outcome],
      replaced.revision,
    );
    assert.deepEqual(appended.bullets[0], replaced.bullets[0]);
    const last = appended.bullets.at(-1)!;
    assert.deepEqual(
      await branch.resolveIntent({
        conversation,
        revision: appended.revision,
        bullet: last.id,
      }),
      last,
    );
    assert.equal(replaced.bullets[0].id, 3);
    assert.equal((await parent.readMetadata()).revision, 0);
  } finally {
    await pair.close();
  }
  const added = await new Deno.Command(Deno.execPath(), {
    args: [
      "run",
      "-A",
      import.meta.dirname + "/io.ts",
      "add_member",
      root + "/room",
      "justin",
    ],
    stderr: "inherit",
  }).output();
  assert(added.success);
  pair = await startTestRoom(root);
  try {
    const branch = pair.a.conversations.find((c) => c.ref[2] === branchId)!;
    assert.equal((await branch.resolveIntent(citation)).text, outcome.text);
    const newcomer = await pair.open("justin");
    try {
      const parent = newcomer.conversations[0];
      assert.equal((await parent.readIntent()).bullets[0].id, 3);
      await assert.rejects(parent.resolveIntent(citation), /unavailable/);
    } finally {
      await newcomer.close();
    }
  } finally {
    await pair.close();
  }
  console.log("Passed branch citation, edits, restart and later invite");
} finally {
  Deno.removeSync(root, { recursive: true });
}
