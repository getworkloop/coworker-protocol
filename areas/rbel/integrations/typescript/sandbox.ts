import { type Capability, RBel, StepLimitExceeded } from "./mod.ts";

export interface SandboxProgram {
  /** Trusted RBel function expression accepting one or more text arguments. */
  receiver: string;
  inputs: ReadonlyMap<string, readonly [string, ...string[]]>;
  /** Loaded in order. Only these documents are visible to this child. */
  sources?: ReadonlyMap<string, string>;
  /** Host-owned callbacks. Their external state is shared across runs. */
  grants?: ReadonlyMap<string, Capability>;
}

function validLimit(n: number) {
  return Number.isSafeInteger(n) && n >= 0;
}

/** Register once per parent as "sandbox/run". For trusted programs only. */
export function sandboxRunner(
  module: WebAssembly.Module,
  programs: ReadonlyMap<string, SandboxProgram>,
  limits: { launches: number; maxBytes: number; maxSteps?: number },
): Capability {
  let remaining = limits.launches;
  const ceiling = limits.maxBytes;
  const maxSteps = limits.maxSteps;
  if (
    !validLimit(remaining) || !validLimit(ceiling) ||
    (maxSteps !== undefined && !validLimit(maxSteps))
  ) {
    throw Error("Invalid sandbox limits");
  }
  const registry = new Map<string, Required<SandboxProgram>>();
  for (const [name, program] of programs) {
    const inputs = new Map<string, [string, ...string[]]>();
    for (const [key, args] of program.inputs) inputs.set(key, [...args]);
    registry.set(name, {
      receiver: program.receiver,
      sources: new Map(program.sources),
      grants: new Map(program.grants),
      inputs,
    });
  }
  return async (request) => {
    if (
      !Array.isArray(request) || request.length < 3 ||
      !request.every((x) => typeof x === "string")
    ) return ["denied", "request"];
    const [name, input, size, ...requested] = request;
    const program = registry.get(name);
    if (!program) return ["denied", "program"];
    const args = program.inputs.get(input);
    if (!args) return ["missing-input", input];
    const max = Number(size);
    if (!validLimit(max) || String(max) !== size || max > ceiling) {
      return ["limit", "bytes"];
    }
    const capabilities: Record<string, Capability> = Object.create(null);
    for (const grant of requested) {
      const handler = program.grants.get(grant);
      if (!handler) return ["denied", "grant"];
      capabilities[grant] = (value) => handler(value);
    }
    if (!remaining) return ["limit", "launches"];
    remaining--;
    try {
      const child = await RBel.create(module, {
        maxSteps,
        sources: program.sources,
        capabilities,
      });
      try {
        for (const path of program.sources.keys()) await child.load(path);
        const [first, ...rest] = args;
        const value = await child.evalText(program.receiver, first, ...rest);
        if (typeof value !== "string") return ["failed", "expected text"];
        if (new TextEncoder().encode(value).length > max) {
          return ["limit", "bytes"];
        }
        return ["ok", value];
      } finally {
        await child.close();
      }
    } catch (error) {
      if (error instanceof StepLimitExceeded) return ["limit", "steps"];
      return ["failed", "evaluation"];
    }
  };
}
