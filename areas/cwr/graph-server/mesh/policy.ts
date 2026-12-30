import { RBel } from "../../../rbel/integrations/typescript/mod.ts";
export async function loadPolicy() {
  const name = "policy.rbel.md";
  const vm = await RBel.create(
    await WebAssembly.compile(await Deno.readFile(Deno.env.get("RBEL_WASM")!)),
    new Map([[name, await Deno.readTextFile(new URL(name, import.meta.url))]]),
  );
  vm.load(name);
  return vm;
}
