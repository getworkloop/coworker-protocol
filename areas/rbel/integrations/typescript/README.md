# Embed RBel in TypeScript

Load RBel documents from TypeScript and keep their state between calls.
For example, you can open a conversation when the program loads and read
it again when the user returns.

Supply a map of root-relative paths to UTF-8 source strings. RBel resolves
nested imports and bundled bindings such as `~cwr`. If a document is missing,
the error includes its resolved path. See [how sessions isolate workspace
state](intent.rbel.md).

## Build and verify

From the repository root with Python 3 and Rust's `wasm32-wasip1` target available, run these commands. The [build script](build-wasm.rbel.md) writes the module outside the checkout.

```sh
export RBEL_WASM="$HOME/.cache/rbel/rbel-typescript.wasm"
sh areas/rbel/integrations/typescript/build-wasm.sh
node areas/rbel/integrations/typescript/test.ts
deno test --allow-env=RBEL_WASM --allow-read=areas/cwr,"$RBEL_WASM" areas/rbel/integrations/typescript/test.ts
```

The [tests](test.ts) use Node with native TypeScript support or Deno. They load [Hello Assistant](../../../cwr/scenarios/hello-assistant.rbel.md), read its conversation twice and leave Codex stopped.

## Use a session

```ts
import { RBel } from "./mod.ts";

const module = await WebAssembly.compile(bytes);
const vm = await RBel.create(module, sources);
try {
  vm.load("areas/cwr/scenarios/hello-assistant.rbel.md");
  const ready = vm.eval("(~= hello/conversation nil)");
  const echoed = vm.evalText("(fn (text) text)", 'She said "hello".');
} finally {
  vm.close();
}
```

Supply the compiled bridge bytes and source map as in the tests. Each load starts from the map root and adds definitions to the same evaluator. Evaluation and loading are synchronous. Pass trusted code to `eval` and the receiver of `evalText`. Its second argument travels separately as data. Closing releases the instance reference and rejects further calls.

Results must have an RBel JSON representation. For references containing symbols, use `nom` to project their names into a tagged JSON array as shown in the test. The bridge allows 1 MiB per encoded source response and evaluation result. An oversized result can follow a successful mutation, so the library never retries automatically.
