import assert from "node:assert/strict";
import { type Project, projectView } from "./project_view.ts";
import { UuidRefs } from "./uuid_refs.ts";

Deno.test("project access follows live grants, bookmarks survive removal and restart", async () => {
  const dir = Deno.makeTempDirSync();
  try {
    const projectGraph = "cwp://01940000-0000-7000-8000-000000000001";
    const refs = UuidRefs.open(dir);
    const shared = refs.ref("conversations", 4);
    const secret = refs.ref("conversations", 1);
    const original = refs.ref("messages", 6);
    const hidden = refs.ref("messages", 2);
    const privateGraph = refs.graphRef;
    const members = new Map<string, "read" | "participate">();
    const conversations = new Set([shared]);
    const project: Project = { graphRef: projectGraph, members, conversations };
    const rows = [{ author: "randall", text: "Review", id: 6 }];
    const store = {
      history(member: string, id: number) {
        assert.equal(id, 4);
        assert.equal(member, "dan");
        return Promise.resolve(rows);
      },
      send(author: string, id: number, text: string) {
        assert.equal(id, 4);
        const row = { author, id: 8, text };
        rows.push(row);
        return Promise.resolve(row);
      },
    };
    const dan = projectView(refs, () => project, "dan", store);
    assert.deepEqual(dan.list(), []);
    assert.equal(await dan.resolve(shared), undefined);
    members.set("dan", "read");
    assert.deepEqual(dan.list(), [shared]);
    assert.equal(await dan.send(shared, "blocked"), undefined);
    members.set("dan", "participate");
    const alias = projectGraph + "/conversations/" + shared.slice(6);
    assert.deepEqual(await dan.resolve(alias), await dan.resolve(shared));
    assert.deepEqual(await dan.resolve(original), {
      author: "randall",
      text: "Review",
      messageRef: original,
      conversationRef: shared,
    });
    for (
      const target of [
        secret,
        hidden,
        privateGraph,
        projectGraph,
        privateGraph + "/conversations/" + shared.slice(6),
        projectGraph + "/messages/" + shared.slice(6),
      ]
    ) {
      assert.equal(await dan.resolve(target), undefined);
      assert.equal(await dan.send(target, "blocked"), undefined);
    }
    const reply = await dan.send(alias, "Reviewed");
    assert(reply);
    assert.equal(reply.author, "dan");
    assert.deepEqual(await dan.resolve(reply.messageRef), reply);
    const pending = dan.resolve(shared);
    members.delete("dan");
    assert.equal(await pending, undefined);
    assert.deepEqual(dan.list(), []);
    for (const target of [shared, alias, original, reply.messageRef]) {
      assert.equal(await dan.resolve(target), undefined);
      assert.equal(await dan.send(target, "blocked"), undefined);
    }
    assert.equal(rows.length, 2);
    members.set("dan", "participate");
    assert.deepEqual(
      await dan.resolve(projectGraph + "/messages/" + original.slice(6)),
      await dan.resolve(original),
    );
    conversations.clear();
    assert.deepEqual(dan.list(), []);
    assert.equal(await dan.resolve(original), undefined);
    assert.equal(await dan.send(shared, "blocked"), undefined);
    refs.close();
    using owner = UuidRefs.open(dir);
    assert.equal(owner.graphRef, privateGraph);
    assert.equal(owner.lookup("conversations", shared), 4);
    assert.equal(owner.lookup("messages", original), 6);
    assert.equal(owner.lookup("messages", reply.messageRef), 8);
    assert.equal(
      owner.lookup("messages", privateGraph + "/messages/" + original.slice(6)),
      6,
    );
  } finally {
    Deno.removeSync(dir, { recursive: true });
  }
});
