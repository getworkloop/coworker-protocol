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
  /** Load only this root and let require resolve its dependencies. */
  entry?: string;
  /** Loaded in order when no entry is specified. Only these documents are visible to this child. */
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
    /** Dispatches per turn. Independent of the cumulative step ceiling. */
    quantum?: number;
    /** Busy refusals do not consume a launch. */
    maxActive?: number;
    /** Total calls across all selected grants, per launch. */
    maxCalls?: number;
    maxMemoryPages?: number;
    timeoutMs?: number;
  },
): {
  (request: unknown, signal?: AbortSignal): Promise<string[]>;
  close(): Promise<void>;
} {
  let remaining = limits.launches;
  const ceiling = limits.maxBytes;
  const { maxSteps, maxMemoryPages, timeoutMs, maxCalls, quantum, maxActive } =
    limits;
  if (
    quantum !== undefined &&
    (!validLimit(quantum) || !quantum || quantum > 0xffffffff)
  ) {
    throw Error("Invalid sandbox quantum");
  }
  if (maxActive !== undefined && (!validLimit(maxActive) || !maxActive)) {
    throw Error("Invalid sandbox capacity");
  }
  if (quantum !== undefined && !supportsProcesses(module)) {
    throw Error("Rebuild RBel Wasm for process scheduling");
  }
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
  const registry = new Map<
    string,
    Required<Omit<SandboxProgram, "entry">> & Pick<SandboxProgram, "entry">
  >();
  for (const [name, program] of programs) {
    const inputs = new Map<string, [string, ...string[]]>();
    for (const [key, args] of program.inputs) inputs.set(key, [...args]);
    if (inputs.has("")) {
      throw Error("Empty input names are reserved for direct data");
    }
    if (
      program.maxInputBytes !== undefined && !validLimit(program.maxInputBytes)
    ) throw Error("Invalid sandbox input limit");
    if (program.entry !== undefined && !program.sources?.has(program.entry)) {
      throw Error("Missing sandbox entry");
    }
    registry.set(name, {
      entry: program.entry,
      maxInputBytes: program.maxInputBytes ?? 0,
      receiver: program.receiver,
      sources: new Map(program.sources),
      grants: new Map(program.grants),
      inputs,
    });
  }
  const active = new Set<AbortController>();
  let closed = false;
  const run = async (request: unknown, owner?: AbortSignal) => {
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
    if (owner?.aborted) return ["failed", "cancelled"];
    if (maxActive !== undefined && active.size >= maxActive) {
      return ["limit", "busy"];
    }
    if (!remaining) return ["limit", "launches"];
    remaining--;

    const controller = new AbortController();
    const { signal } = controller;
    const cancel = () => controller.abort();
    owner?.addEventListener("abort", cancel, { once: true });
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
        // Settle the JSPI stack even if the driver ignores cancellation.
        // Each launch and wait has a distinct signal and promise.
        return new Promise((resolve, reject) => {
          const abort = () => reject(signal.reason);
          signal.addEventListener("abort", abort, { once: true });
          Promise.resolve().then(() => {
            signal.throwIfAborted();
            return handler(value, signal);
          }).then(resolve, reject).finally(() =>
            signal.removeEventListener("abort", abort)
          );
        });
      };
    }
    const job: SandboxJob = {
      module,
      sources: program.sources,
      entry: program.entry,
      quantum,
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
        ? await evaluateChild(job, capabilities, undefined, signal)
        : await runWorker(job, capabilities, timeoutMs, signal);
      if (exceeded) return ["limit", "calls"];
      if (closed) return ["failed", "closed"];
      return signal.aborted ? ["failed", "cancelled"] : reply;
    } finally {
      owner?.removeEventListener("abort", cancel);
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

function supportsProcesses(module: WebAssembly.Module) {
  return WebAssembly.Module.exports(module).some((x) =>
    x.kind === "function" && x.name === "rbel_process_quantum"
  );
}

export interface EvaluationJob {
  module: WebAssembly.Module;
  form: string;
  max: number;
  maxSteps: number;
  maxMemoryPages: number;
}

export interface SandboxJob {
  entry?: string;
  quantum?: number;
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
  job: SandboxJob | EvaluationJob,
  capabilities: Record<string, Capability>,
  waitForForm?: () => Promise<string>,
  signal?: AbortSignal,
) {
  const { module, max, maxSteps, maxMemoryPages } = job;
  const dynamic = "form" in job;
  try {
    const child = await RBel.create(module, {
      datums: !dynamic,
      process: supportsProcesses(module)
        ? {
          quantum: dynamic ? 65536 : job.quantum ?? 65536,
          signal,
        }
        : undefined,
      prepareDatum: Boolean(waitForForm),
      maxSteps,
      sources: dynamic ? undefined : job.sources,
      maxMemoryPages,
      capabilities: dynamic ? {} : capabilities,
    });
    try {
      if (dynamic) {
        if (!child.evalDatum) return ["failed", "configuration"];
        const result = await child.evalDatum(
          waitForForm ? await waitForForm() : job.form,
        );
        if (typeof result !== "string") return ["failed", "result"];
        if (new TextEncoder().encode(result).length > max) {
          return ["limit", "bytes"];
        }
        return ["datum", result];
      }
      const { sources, receiver, args } = job;
      for (
        const path of job.entry === undefined ? sources.keys() : [job.entry]
      ) {
        signal?.throwIfAborted();
        await child.load(path);
      }
      signal?.throwIfAborted();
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
  job: SandboxJob | EvaluationJob,
  capabilities: Record<string, Capability>,
  ms: number,
  signal: AbortSignal,
  prepared?: Worker,
): Promise<string[]> {
  return new Promise((resolve) => {
    const end = performance.now() + ms;
    const timeout = ["limit", "time"];
    if (!ms) {
      prepared?.terminate();
      return resolve(timeout);
    }
    let worker: Worker;
    try {
      worker = prepared ??
        new Worker(new URL("./sandbox_worker.ts", import.meta.url), {
          type: "module",
        });
    } catch {
      return resolve(["failed", "worker"]);
    }
    let done = false;
    let sequence = 0;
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
      if (data.wait !== sequence + 1 || !Number.isSafeInteger(data.wait)) {
        return;
      }
      sequence = data.wait;
      const handler = capabilities[data.name];
      if (!handler) return finish(["denied", "grant"]);
      try {
        const reply = await handler(data.value);
        if (done) return;
        if (performance.now() >= end) return finish(timeout);
        worker.postMessage({ wait: data.wait, reply });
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

/** Experimental sandbox/eval for controlled runs. No application grants. */
export function sandboxEvaluator(
  module: WebAssembly.Module,
  limits: {
    launches: number;
    maxInputBytes: number;
    maxBytes: number;
    maxSteps: number;
    maxMemoryPages: number;
    timeoutMs: number;
  },
): {
  (request: unknown): Promise<string[]>;
  prepare(): Promise<boolean>;
  close(): Promise<void>;
} {
  const {
    launches,
    maxInputBytes,
    maxBytes,
    maxSteps,
    maxMemoryPages,
    timeoutMs,
  } = limits;
  if (
    ![launches, maxInputBytes, maxBytes, maxSteps, maxMemoryPages, timeoutMs]
      .every(validLimit) ||
    maxMemoryPages < 128 || maxMemoryPages > 65536 || timeoutMs > 2147483647
  ) {
    throw Error("Invalid evaluation limits");
  }
  if (
    !WebAssembly.Module.exports(module).some((x) =>
      x.name === "rbel_eval_datum" && x.kind === "function"
    ) ||
    !WebAssembly.Module.imports(module).some((x) =>
      x.module === "env" && x.name === "memory" && x.kind === "memory"
    )
  ) {
    throw Error("Rebuild the sandbox module for runtime forms");
  }

  // One disposable worker at a time per parent. Each accepted attempt
  // consumes a launch even when parsing or evaluation fails.
  let active: AbortController | undefined;
  let remaining = launches;
  let closed = false;
  let spare: Worker | undefined;
  let cancelPreparation: (() => void) | undefined;
  const evaluate = async (request: unknown) => {
    if (closed) return ["failed", "closed"];
    if (
      !Array.isArray(request) || !request.length || request.length > 4 ||
      !request.every((x) => typeof x === "string" && x.isWellFormed())
    ) return ["denied", "request"];
    const [form, ...options] = request;
    if (new TextEncoder().encode(form).length > maxInputBytes) {
      return ["limit", "input"];
    }
    const job: EvaluationJob = {
      module,
      form,
      max: maxBytes,
      maxSteps,
      maxMemoryPages,
    };
    let deadline = timeoutMs;
    const seen = new Set<string>();
    for (const option of options) {
      const match = /^\((steps|timeout-ms|memory-mb) (0|[1-9][0-9]*)\)$/.exec(
        option,
      );
      if (!match || seen.has(match[1])) return ["denied", "limits"];
      const [, key, digits] = match;
      seen.add(key);
      const value = Number(digits);
      if (!validLimit(value)) return ["denied", "limits"];
      switch (key) {
        case "steps":
          if (value > maxSteps) return ["denied", "limits"];
          job.maxSteps = value;
          break;
        case "timeout-ms":
          if (value > timeoutMs) return ["denied", "limits"];
          deadline = value;
          break;
        case "memory-mb":
          if (value < 8 || value * 16 > maxMemoryPages) {
            return ["denied", "limits"];
          }
          job.maxMemoryPages = value * 16;
      }
    }
    if (active) return ["limit", "busy"];
    if (!remaining) return ["limit", "launches"];
    remaining--;
    active = new AbortController();
    try {
      cancelPreparation?.();
      let worker = spare;
      spare = undefined;
      // A lower ceiling must hold from the first allocation and dispatch.
      if (job.maxSteps !== maxSteps || job.maxMemoryPages !== maxMemoryPages) {
        worker?.terminate();
        worker = undefined;
      }
      return await runWorker(
        job,
        Object.create(null),
        deadline,
        active.signal,
        worker,
      );
    } finally {
      active = undefined;
    }
  };
  // Host-only and opt-in. No form or grant crosses during preparation.
  // A request racing startup cancels it and runs cold under its own timer.
  evaluate.prepare = async () => {
    if (closed || active || !remaining || !timeoutMs || cancelPreparation) {
      return false;
    }
    if (spare) return true;
    const end = performance.now() + timeoutMs;
    let worker: Worker;
    try {
      worker = new Worker(new URL("./sandbox_worker.ts", import.meta.url), {
        type: "module",
      });
    } catch {
      return false;
    }
    return await new Promise<boolean>((resolve) => {
      const cancel = () => {
        if (cancelPreparation !== cancel) return;
        cancelPreparation = undefined;
        clearTimeout(timer);
        worker.terminate();
        resolve(false);
      };
      cancelPreparation = cancel;
      const timer = setTimeout(cancel, Math.max(0, end - performance.now()));
      worker.onerror = (event) => {
        event.preventDefault();
        if (spare === worker) {
          spare = undefined;
          worker.terminate();
        } else cancel();
      };
      worker.onmessage = ({ data }) => {
        if (cancelPreparation !== cancel) return;
        if (!data.ready || performance.now() >= end) return cancel();
        clearTimeout(timer);
        cancelPreparation = undefined;
        spare = worker;
        resolve(true);
      };
      try {
        const job: EvaluationJob = {
          module,
          form: "",
          max: maxBytes,
          maxSteps,
          maxMemoryPages,
        };
        worker.postMessage({ job, prepare: true });
      } catch {
        cancel();
      }
    });
  };
  evaluate.close = async () => {
    cancelPreparation?.();
    spare?.terminate();
    spare = undefined;
    closed = true;
    active?.abort();
  };
  return evaluate;
}
