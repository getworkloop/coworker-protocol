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
  const capabilities = Object.fromEntries(
    ("form" in job ? [] : job.grants).map((
      name,
    ) => [name, (value: unknown) =>
      new Promise((resolve) => {
        port.onmessage = ({ data }) => resolve(data.reply);
        port.postMessage({ name, value });
      })]
    ),
  );
  let remaining: number | undefined;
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
    (value) => {
      remaining = value;
    },
  );
  port.postMessage({ result, remaining });
};
