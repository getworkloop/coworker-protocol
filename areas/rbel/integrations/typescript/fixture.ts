import { readFileSync } from "node:fs";
import { homedir } from "node:os";
import { env } from "node:process";

const wasm = await WebAssembly.compile(
  readFileSync(
    env.RBEL_WASM ?? homedir() + "/.cache/rbel/rbel-typescript.wasm",
  ),
);
const entry = "areas/cwr/scenarios/hello-assistant.rbel.md";
const nested = "areas/cwr/adapters/model-response.rbel.md";
const root = new URL("../../../../", import.meta.url);
const files = new Map(
  [
    entry,
    nested,
    "areas/cwr/adapters/software.rbel.md",
    "areas/cwr/adapters/codex-model.rbel.md",
    "areas/cwr/adapters/codex-app-server.rbel.md",
    "areas/cwr/assistant-defaults.rbel.md",
  ].map((path) => [path, readFileSync(new URL(path, root), "utf8")] as const),
);

export { entry, files, nested, wasm };
