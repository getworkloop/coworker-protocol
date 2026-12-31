// One fresh worker per deadline. The evaluator makes one host call at a time.
import {
  evaluateChild,
  type EvaluationJob,
  type SandboxJob,
} from "./sandbox.ts";

const port = globalThis as unknown as {
  onmessage: (event: MessageEvent) => void;
  postMessage(value: unknown): void;
};

port.onmessage = async (
  { data }: { data: { job: SandboxJob | EvaluationJob; prepare?: boolean } },
) => {
  const job = data.job;
  // The private port identifies the launch. Correlate waits within it too.
  let sequence = 0;
  const capabilities = Object.fromEntries(
    ("form" in job ? [] : job.grants).map((
      name,
    ) => [name, (value: unknown) =>
      new Promise((resolve) => {
        const wait = ++sequence;
        port.onmessage = ({ data }) => {
          if (data.wait === wait) resolve(data.reply);
        };
        port.postMessage({ wait, name, value });
      })]
    ),
  );
  const result = await evaluateChild(
    job,
    capabilities,
    data.prepare
      ? () =>
        new Promise<string>((resolve) => {
          port.onmessage = ({ data }) => resolve(data.job.form);
          port.postMessage({ ready: true });
        })
      : undefined,
  );
  port.postMessage({ result });
};
