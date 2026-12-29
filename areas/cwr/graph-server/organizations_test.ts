import assert from "node:assert/strict";
import { bundle } from "./recovery.ts";
import {
  create,
  GraphServer,
  list,
  restore,
  type Session,
  snapshot,
  stop,
} from "./server.ts";

const root = Deno.makeTempDirSync({ dir: "/tmp", prefix: "labs-" });
const destination = Deno.makeTempDirSync({
  dir: "/tmp",
  prefix: "labs-restore-",
});
const probe = Deno.listen({ hostname: "127.0.0.1", port: 0 });
const port = probe.addr.port;
probe.close();
const invites = new Map<string, Uint8Array>();
function owner(principal: string): Session {
  return {
    principal,
    grants: () => [create, list, stop],
    deliver(bytes) {
      const saved = invites.get(principal);
      if (saved) {
        assert(
          saved.every((b, i) => bytes[i] === b) &&
            bytes.length === saved.length,
        );
      }
      invites.set(principal, bytes);
    },
  };
}
const directory = owner("directory"),
  protocol = owner("editor"),
  workloop = owner("engineer");
const labs = {
  action: create,
  requestId: "one",
  pack: "coworker-labs",
} as const;
const standards = { ...labs, name: "coworkerprotocol.org" };
const product = { ...labs, name: "Workloop" };
const browse = { action: list, requestId: "catalog" } as const;
let server = new GraphServer(root, port);
try {
  for (
    const invalid of [
      { ...labs, pack: "../organization.rbel.md" },
      { ...labs, pack: "" },
      { ...labs, resources: [] },
      { ...labs, name: "Workloop\n" },
      { ...browse, pack: "coworker-labs" },
    ]
  ) await assert.rejects(server.invoke(directory, invalid), /Invalid request/);
  await assert.rejects(
    server.invoke(directory, { ...labs, name: "Other" }),
    /Denied/,
  );
  await assert.rejects(
    server.invoke({ ...directory, grants: () => [list] }, labs),
    /Denied/,
  );
  assert.equal(invites.size, 0);
  assert(!Array.from(Deno.readDirSync(root)).some((e) => e.isDirectory));
  const [company] = await server.invoke(directory, labs);
  const [rootEntry, first, second] = company.organization!;
  assert.deepEqual(rootEntry.slice(1), ["organization", "Coworker Labs, PBC"]);
  assert.deepEqual(first.slice(1), ["division", standards.name, rootEntry[0]]);
  assert.deepEqual(second.slice(1), ["division", product.name, rootEntry[0]]);
  console.log("Directory and validation passed");
  const [editor] = await server.invoke(protocol, standards);
  await assert.rejects(
    server.invoke({
      ...workloop,
      deliver(bytes) {
        workloop.deliver(bytes);
        throw Error("lost delivery");
      },
    }, product),
    /lost delivery/,
  );
  const [engineer] = await server.invoke(workloop, product);
  const graphs = [company, editor, engineer];
  assert.equal(new Set(graphs.map((g) => g.id)).size, 3);
  const ids = graphs.flatMap((g) => g.organization!.map(([id]) => id));
  assert.equal(new Set(ids).size, 9);
  for (const id of ids) assert.match(id, /^[0-9a-f-]{36}$/);
  for (const division of [editor, engineer]) {
    const [a, b, c] = division.organization!;
    assert.deepEqual(a.slice(1), ["team", "@prod", "A", "delivery"]);
    assert.deepEqual(b.slice(1), [
      "team",
      "@eng",
      "B",
      "engineering",
      ...(division === engineer ? [c[0]] : []),
    ]);
    assert.deepEqual(c.slice(1), ["team", "@infra", "C", "infrastructure"]);
  }
  console.log("Separate graphs, rosters and lost delivery retry passed");
  await server.close();
  server = new GraphServer(root, port);
  await server.restore();
  for (const [i, session] of [directory, protocol, workloop].entries()) {
    const { name, id } = graphs[i];
    assert.deepEqual(await server.invoke(session, browse), [{ name, id }]);
    assert.deepEqual(
      await server.invoke(session, [labs, standards, product][i]),
      [graphs[i]],
    );
  }
  await assert.rejects(
    server.invoke(directory, {
      action: stop,
      requestId: "stop",
      graphRef: engineer.id,
    }),
    /Denied/,
  );
  await assert.rejects(server.invoke(workloop, standards), /Conflicting/);
  await assert.rejects(
    server.invoke(workloop, { action: create, requestId: "one" }),
    /Conflicting/,
  );
  await assert.rejects(
    server.invoke({ ...workloop, grants: () => [] }, product),
    /Denied/,
  );
  console.log(
    "Restart, identity, owner visibility, grant removal and conflicting retries passed",
  );

  // Move the third room into the first slot on a clean manager.
  const graphRef = engineer.id;
  const operator: Session = { ...workloop, grants: () => [snapshot, restore] };
  const entry = [{ name: product.name, id: graphRef }];
  const take = { action: snapshot, graphRef, requestId: "backup" } as const;
  assert.deepEqual(
    await server.invoke(workloop, {
      action: stop,
      graphRef,
      requestId: "offline",
    }),
    entry,
  );
  assert.deepEqual(await server.invoke(operator, take), entry);
  await server.close();
  Deno.renameSync(
    bundle(root, graphRef, take.requestId),
    bundle(destination, graphRef, take.requestId),
  );
  server = new GraphServer(destination, port);
  assert.deepEqual(
    await server.invoke(operator, { ...take, action: restore }),
    entry,
  );
  assert.deepEqual(await server.invoke(directory, browse), []);
  assert.deepEqual(await server.invoke(workloop, browse), entry);
  assert.deepEqual(await server.invoke(workloop, product), [engineer]);
  console.log(
    "Restored organization retained its owner, name, resources and invitation",
  );
} finally {
  await server.close();
  Deno.removeSync(destination, { recursive: true });
  Deno.removeSync(root, { recursive: true });
}
