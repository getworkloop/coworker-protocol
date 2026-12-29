// Single-user example. The private directory belongs to the local operator.
import { join } from "node:path";
import { create, GraphServer, list, type Session } from "./server.ts";

const [root, port] = Deno.args;
if (!root || !port) throw Error("Expected private directory and first port");
const server = new GraphServer(root, Number(port));
const operator: Session = {
  principal: "local-" + Deno.uid(),
  grants: () => [create, list],
  deliver(bytes) {
    const temp = Deno.makeTempFileSync({ dir: root });
    Deno.writeFileSync(temp, bytes, { mode: 0o600 });
    Deno.renameSync(temp, join(root, "Playground.invite"));
  },
};
try {
  await server.restore();
  await server.invoke(operator, {
    action: create,
    requestId: "first",
    name: "Playground",
  });
  console.log(
    await server.invoke(operator, { action: list, requestId: "catalog" }),
  );
  console.log(
    "Open Playground.invite in the private directory. Press Enter to stop.",
  );
  await Deno.stdin.read(new Uint8Array(1));
} finally {
  await server.close();
}
