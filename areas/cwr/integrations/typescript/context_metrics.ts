import { ContextMetrics } from "../../../../projects/teamworkloop/context_metrics.ts";
import type { denoSubprocessHost } from "../../../rbel/integrations/typescript/deno_subprocess.ts";

// Both Hello Assistant checks run one Codex process with serial requests.
// Observe the existing capability without changing the model adapter.
export function observeCodex(host: ReturnType<typeof denoSubprocessHost>) {
  let metrics = new ContextMetrics();
  return Object.assign(async (request: unknown) => {
    const response = await host(request);
    if (Array.isArray(request)) {
      if (request[0] === "write" && request[2] !== "\n") {
        metrics.write(request[2]);
      }
      if (request[0] === "read-line" && Array.isArray(response)) {
        metrics.read(response[0]);
        if (metrics.finished) metrics = new ContextMetrics();
      }
    }
    return response;
  }, {
    close: () => {
      metrics.finish();
      return host.close?.() ?? Promise.resolve();
    },
  });
}
