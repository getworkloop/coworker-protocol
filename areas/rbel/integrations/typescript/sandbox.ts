import {
  type Capability,
  MemoryLimitExceeded,
  RBel,
  StepLimitExceeded,
} from "./mod.ts";

/** The signal expires when this launch ends, including cancellation. */
export type SandboxGrant = (request: unknown, signal: AbortSignal) => unknown;

export interface SandboxProgram {
  /** Trusted RBel function expression accepting one or more text arguments. */
  receiver: string;
  inputs: ReadonlyMap<string, readonly [string, ...string[]]>;
  /** Allow one parent-supplied datum up to this many encoded bytes. */
  maxInputBytes?: number;
  /** Loaded in order. Only these documents are visible to this child. */
  sources?: ReadonlyMap<string, string>;
  /** Host-owned callbacks. Their external state is shared across runs. */
  grants?: ReadonlyMap<string, SandboxGrant>;
}

function validLimit(n: number) {
  return Number.isSafeInteger(n) && n >= 0;
}

/** Register once per parent as "sandbox/run". For trusted programs only. */
export function sandboxRunner(
  module: WebAssembly.Module,
  programs: ReadonlyMap<string, SandboxProgram>,
  limits: {
    launches: number;
    maxBytes: number;
    maxSteps?: number;
    /** Total calls across all selected grants, per launch. */
    maxCalls?: number;
    maxMemoryPages?: number;
    timeoutMs?: number;
  },
): Capability {
  let remaining = limits.launches;
  const ceiling = limits.maxBytes;
  const { maxSteps, maxMemoryPages, timeoutMs, maxCalls } = limits;
  if (
    maxMemoryPages !== undefined &&
    (!validLimit(maxMemoryPages) || maxMemoryPages < 128 ||
      maxMemoryPages > 65536)
  ) throw Error("Invalid sandbox memory pages");
  if (
    timeoutMs !== undefined &&
    (!validLimit(timeoutMs) || timeoutMs > 2147483647)
  ) throw Error("Invalid sandbox timeout");
  const imports = WebAssembly.Module.imports(module);
  const bounded = imports.some((i) =>
    i.kind === "memory" && i.module === "env" && i.name === "memory"
  );
  if (bounded !== (maxMemoryPages !== undefined)) {
    throw Error("Use the sandbox Wasm build with maxMemoryPages");
  }
  if (
    !validLimit(remaining) || !validLimit(ceiling) ||
    (maxCalls !== undefined && !validLimit(maxCalls)) ||
    (maxSteps !== undefined && !validLimit(maxSteps))
  ) {
    throw Error("Invalid sandbox limits");
  }
  const registry = new Map<string, Required<SandboxProgram>>();
  for (const [name, program] of programs) {
    const inputs = new Map<string, [string, ...string[]]>();
    for (const [key, args] of program.inputs) inputs.set(key, [...args]);
    if (inputs.has("")) {
      throw Error("Empty input names are reserved for direct data");
    }
    if (
      program.maxInputBytes !== undefined && !validLimit(program.maxInputBytes)
    ) throw Error("Invalid sandbox input limit");
    registry.set(name, {
      maxInputBytes: program.maxInputBytes ?? 0,
      receiver: program.receiver,
      sources: new Map(program.sources),
      grants: new Map(program.grants),
      inputs,
    });
  }
  const active = new Set<AbortController>();
  let closed = false;
  const run: Capability = async (request) => {
    if (closed) return ["failed", "closed"];
    if (
      !Array.isArray(request) || request.length < 3 ||
      !request.every((x) => typeof x === "string")
    ) return ["denied", "request"];
    const [name, input, size, ...requested] = request;
    const program = registry.get(name);
    if (!program) return ["denied", "program"];
    let args = program.inputs.get(input);
    const direct = input === "";
    if (direct) {
      const encoded = requested.shift();
      if (!program.maxInputBytes || !encoded) return ["denied", "input"];
      if (new TextEncoder().encode(encoded).length > program.maxInputBytes) {
        return ["limit", "input"];
      }
      args = [encoded];
    }
    if (!args) return ["missing-input", input];
    const max = Number(size);
    if (!validLimit(max) || String(max) !== size || max > ceiling) {
      return ["limit", "bytes"];
    }
    if (requested.some((name) => !program.grants.has(name))) {
      return ["denied", "grant"];
    }
    if (!remaining) return ["limit", "launches"];
    remaining--;

    const controller = new AbortController();
    const { signal } = controller;
    let calls = 0;
    let exceeded = false;
    const capabilities: Record<string, Capability> = Object.create(null);
    for (const name of requested) {
      const handler = program.grants.get(name)!;
      capabilities[name] = (value) => {
        signal.throwIfAborted();
        if (maxCalls !== undefined && calls >= maxCalls) {
          exceeded = true;
          controller.abort();
          throw Error("Sandbox call limit exceeded");
        }
        calls++;
        return handler(value, signal);
      };
    }
    const job: SandboxJob = {
      module,
      sources: program.sources,
      receiver: program.receiver,
      args,
      direct,
      grants: requested,
      max,
      maxSteps,
      maxMemoryPages,
    };
    active.add(controller);
    try {
      const reply = timeoutMs === undefined
        ? await evaluateChild(job, capabilities)
        : await runWorker(job, capabilities, timeoutMs, signal);
      if (exceeded) return ["limit", "calls"];
      return closed ? ["failed", "closed"] : reply;
    } finally {
      active.delete(controller);
      controller.abort();
    }
  };
  run.close = async () => {
    closed = true;
    for (const controller of active) controller.abort();
  };
  return run;
}

export interface SandboxJob {
  module: WebAssembly.Module;
  sources: ReadonlyMap<string, string>;
  receiver: string;
  args: readonly [string, ...string[]];
  direct: boolean;
  grants: string[];
  max: number;
  maxSteps?: number;
  maxMemoryPages?: number;
}

export async function evaluateChild(
  job: SandboxJob,
  capabilities: Record<string, Capability>,
) {
  const { module, sources, receiver, args, max, maxSteps, maxMemoryPages } =
    job;
  try {
    const child = await RBel.create(module, {
      datums: true,
      maxSteps,
      sources,
      maxMemoryPages,
      capabilities,
    });
    try {
      for (const path of sources.keys()) await child.load(path);
      // Only the registered receiver is code. Keep every argument in the
      // text channel and decode direct inputs as data inside the child.
      const call = job.direct
        ? "(invoke (rbel/capability 'read-datum (first args)))"
        : "(apply invoke args)";
      const wrapper = `(let invoke ${receiver}
        (fn args
          (let answer ${call}
            (if (and answer (string? answer))
                (list "ok" answer)
                (list "datum" (rbel/capability 'write-datum answer))))))`;
      const [kind, value] = await child.evalList(wrapper, ...args);
      if ((kind !== "ok" && kind !== "datum") || typeof value !== "string") {
        return ["failed", "result"];
      }
      if (new TextEncoder().encode(value).length > max) {
        return ["limit", "bytes"];
      }
      return [kind, value];
    } finally {
      await child.close();
    }
  } catch (error) {
    if (error instanceof MemoryLimitExceeded) return ["limit", "memory"];
    if (error instanceof StepLimitExceeded) return ["limit", "steps"];
    return ["failed", "evaluation"];
  }
}

// A host timer stays runnable even when the evaluator is computing
// synchronously. Never register a callback that wasn't selected for this run.
function runWorker(
  job: SandboxJob,
  capabilities: Record<string, Capability>,
  ms: number,
  signal: AbortSignal,
): Promise<string[]> {
  return new Promise((resolve) => {
    const end = performance.now() + ms;
    const timeout = ["limit", "time"];
    if (!ms) return resolve(timeout);
    let worker: Worker;
    try {
      worker = new Worker(new URL("./sandbox_worker.ts", import.meta.url), {
        type: "module",
      });
    } catch {
      return resolve(["failed", "worker"]);
    }
    let done = false;
    const cancel = () => finish(["failed", "closed"]);
    signal.addEventListener("abort", cancel, { once: true });
    const timer = setTimeout(
      () => finish(timeout),
      Math.max(0, Math.ceil(end - performance.now())),
    );
    function finish(result: string[]) {
      if (done) return;
      done = true;
      signal.removeEventListener("abort", cancel);
      clearTimeout(timer);
      worker.terminate();
      resolve(result);
    }
    worker.onerror = (event) => {
      event.preventDefault();
      finish(["failed", "worker"]);
    };
    worker.onmessage = async ({ data }) => {
      if (done) return;
      if (performance.now() >= end) return finish(timeout);
      if (data.result) return finish(data.result);
      const handler = capabilities[data.name];
      if (!handler) return finish(["denied", "grant"]);
      try {
        const reply = await handler(data.value);
        if (done) return;
        if (performance.now() >= end) return finish(timeout);
        worker.postMessage({ reply });
      } catch {
        if (!done) finish(["failed", "evaluation"]);
      }
    };
    try {
      worker.postMessage({ job });
    } catch {
      finish(["failed", "worker"]);
    }
  });
}
