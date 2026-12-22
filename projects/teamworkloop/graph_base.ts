import { join } from "node:path";

// The room owns this public name. Dial addresses and TLS certificates can change.
export function graphBase(folder: string, configured?: string) {
  const path = join(folder, "graph-base");
  let saved: string | undefined;
  try {
    saved = Deno.readTextFileSync(path).trim();
  } catch (e) {
    if (!(e instanceof Deno.errors.NotFound)) throw e;
  }
  if (saved !== undefined && configured && configured !== saved) {
    throw Error("Configured graph base differs from the saved room identity");
  }
  const base = saved ?? configured;
  if (base === undefined) return;
  if (
    !/^cwp:\/\/(?:[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?\.)+[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?\/graphs\/[a-z0-9][a-z0-9_-]{0,127}$/
      .test(base)
  ) throw Error("Expected cwp://<authority>/graphs/<id>");
  if (saved === undefined) {
    Deno.writeTextFileSync(path, base + "\n", { createNew: true, mode: 0o600 });
  }
  return base;
}
