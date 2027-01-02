// The room operator supplies the policy. The worker has no file or program selector.
import { sandboxRunner } from "../../areas/rbel/integrations/typescript/sandbox.ts";

const program = "current-title-v1";
const receiver = "(fn (x) x)";
const bounds = {
  maxCalls: 0,
  maxMemoryPages: 1024,
  maxBytes: 4096,
  timeoutMs: 30000,
};

type TitlePolicy = {
  issuer: string;
  decision: string;
  valid_from: number;
  expires_at: number;
  program_scope: number;
  spend_scope: number;
  limits: [number, number][];
};

function validate(policy: TitlePolicy) {
  const positive = (x: unknown): x is number =>
    typeof x === "number" && Number.isSafeInteger(x) && x > 0;
  const {
    issuer,
    decision,
    valid_from,
    expires_at,
    program_scope,
    spend_scope,
    limits,
  } = policy;
  if (
    Object.keys(policy).length !== 7 ||
    typeof issuer !== "string" || !/^[a-z]{1,64}$/.test(issuer) ||
    typeof decision !== "string" || !/^[A-Za-z0-9_-]{1,64}$/.test(decision) ||
    !Number.isSafeInteger(valid_from) || valid_from < 0 ||
    !positive(expires_at) || expires_at <= valid_from ||
    !positive(program_scope) || !positive(spend_scope) ||
    !Array.isArray(limits) || limits.length === 0 ||
    !limits.every((pair) =>
      Array.isArray(pair) && pair.length === 2 && positive(pair[0]) &&
      positive(pair[1]) && pair[1] <= 1_000_000_000
    ) || limits.length !== new Set(limits.map(([n]) => n)).size
  ) throw Error("Invalid title-budget.json");
  return [
    issuer,
    decision,
    valid_from,
    expires_at,
    program_scope,
    spend_scope,
    limits,
  ];
}

export async function titleReader(folder: string, file: string) {
  if (!file.startsWith("/")) {
    throw Error("Use an absolute path for TEAMWORKLOOP_TITLE_WASM");
  }
  const settings = validate(
    JSON.parse(await Deno.readTextFile(folder + "/title-budget.json")),
  );
  const bytes = await Deno.readFile(file);
  const module = await WebAssembly.compile(bytes);
  if (
    !WebAssembly.Module.exports(module).some((e) =>
      e.name === "rbel_steps_remaining"
    )
  ) {
    throw Error("The title reader requires the metered RBel sandbox build");
  }
  const spec = new TextEncoder().encode(
    JSON.stringify([program, receiver, bounds]),
  );
  const identity = new Uint8Array(spec.length + bytes.length);
  identity.set(spec);
  identity.set(bytes, spec.length);
  const digest = await crypto.subtle.digest("SHA-256", identity);
  const build = Array.from(
    new Uint8Array(digest),
    (b) => b.toString(16).padStart(2, "0"),
  ).join("");

  return {
    config: [...settings, build],
    async run(maximum: number, title: string, expectedBuild: string) {
      if (build !== expectedBuild) throw Error("Mismatched title reader build");
      const readings: number[] = [];
      const runner = sandboxRunner(
        module,
        new Map([[program, {
          receiver,
          inputs: new Map([["title", [title] as [string]]]),
        }]]),
        {
          ...bounds,
          launches: 1,
          maxSteps: maximum,
          onRemaining: (remaining) => readings.push(remaining),
        },
      );
      try {
        const result = await runner([
          program,
          "title",
          String(bounds.maxBytes),
        ]);
        if (readings.length !== 1) return null;
        const [remaining] = readings;
        if (
          !Number.isSafeInteger(remaining) || remaining < 0 ||
          remaining > maximum
        ) return null;
        if (Array.isArray(result)) {
          const [kind, value] = result;
          if (kind === "ok" && value === title) {
            return ["settled", remaining, value, build];
          }
          if (kind === "limit" && value === "steps" && remaining === 0) {
            return ["exhausted", remaining, null, build];
          }
        }
        return ["failed", remaining, null, build];
      } finally {
        await runner.close?.();
      }
    },
  };
}
