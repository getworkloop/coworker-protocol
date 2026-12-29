import assert from "node:assert/strict";
import { Projects, register } from "./projects.ts";
import { UuidRefs } from "./uuid_refs.ts";
import { readData } from "./wire.ts";

Deno.test("registration, targeted acceptance and stale retries across re-invitation", () => {
  const dir = Deno.makeTempDirSync(), cwd = Deno.cwd();
  try {
    Deno.chdir(dir);
    Deno.mkdirSync("randall");
    Deno.mkdirSync("dan");
    register("randall", 24120);
    using owner = UuidRefs.open("randall");
    using guest = UuidRefs.open("dan");
    const r = new Projects("randall", owner);
    const d = new Projects("dan", guest);
    try {
      const target = "dan@" + owner.ref("conversations", 4);
      const share = (id: string) =>
        r.request("randall", id, "@graph_server--share--project", target)
          ?.summary?.split(" ").at(-1);
      const revoke = (id: string) =>
        r.request("randall", id, "@graph_server--revoke--project", target);
      const accept = (ref: string) =>
        d.request("dan", "accept", "@graph_server--accept--project", ref)
          ?.invitation;
      assert(!share("missing"));
      register("dan", 24121);
      assert.throws(() => register("dan", 24122));
      r.listen("127.0.0.1", 24120, "cert");
      assert.notEqual(r.members()[0][0], d.members()[0][0]);
      const first = share("first")!;
      assert(first);
      revoke("withdraw");
      assert(!accept(first));
      assert(!share("first"));
      const second = share("second")!;
      assert.notEqual(first, second);
      const file = accept(second)!;
      assert.equal(accept(second), file);
      const { token } = readData<{ token: string }>(file);
      const session = r.login(token, true)!;
      assert(session && r.active(session));
      assert(!d.login(token, true));
      revoke("withdraw");
      assert(r.active(session));
      revoke("remove");
      assert(!r.active(session));
      assert(!r.login(token, true));
      assert(!accept(second));
    } finally {
      r.close();
      d.close();
    }
  } finally {
    Deno.chdir(cwd);
    Deno.removeSync(dir, { recursive: true });
  }
});
