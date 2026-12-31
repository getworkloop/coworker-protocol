// Synthetic worker and inline half of coworkers/rbel-host/tests/process_parity.rs.
import { sandboxRunner } from "../../../areas/rbel/integrations/typescript/sandbox.ts";
const [path, form, turns] = Deno.args;
const wasm = await WebAssembly.compile(await Deno.readFile(path));
for (const timeoutMs of [undefined, 15000]) {
  const grants = new Map(
    ["query", "propose"].map((name) => [name, async (value: unknown) => {
      console.log(name, value);
      return value;
    }]),
  );
  const program:
    import("../../../areas/rbel/integrations/typescript/sandbox.ts").SandboxProgram =
      {
        grants,
        receiver: "(fn (x) " + form + ")",
        inputs: new Map([["key", ["unused"]]]),
      };
  const run = sandboxRunner(wasm, new Map([["probe", program]]), {
    launches: 1,
    maxBytes: 64,
    maxCalls: 2,
    maxSteps: 2000000,
    quantum: Number(turns),
    timeoutMs,
  });
  console.log(...await run(["probe", "key", "64", "query", "propose"]));
  await run.close();
}
