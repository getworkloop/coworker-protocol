import { connectRoom } from "./remote.ts";
import { TextLineStream } from "jsr:@std/streams@1/text-line-stream";

export async function startTestRoom(
  root: string,
  status: boolean | "control" = false,
  publisher = false,
) {
  const folder = root + "/room";
  Deno.writeTextFileSync(
    root + "/codex",
    `#!/bin/sh
exec deno run -A "${import.meta.dirname}/fake_codex.ts" "$@"
`,
    { mode: 0o700 },
  );

  const host = new Deno.Command(Deno.execPath(), {
    args: [
      "run",
      "-A",
      import.meta.dirname + "/io.ts",
      "chat",
      "host",
      folder,
      "--port",
      "0",
      "--assistant",
      ...(publisher ? ["--publisher"] : []),
      ...(status === "control" ? ["--control"] : status ? ["--status"] : []),
    ],
    env: {
      TEAMWORKLOOP_CODEX_HOME: root,
      PATH: root + ":" + Deno.env.get("PATH"),
    },
    stdout: "piped",
  }).spawn();
  const lines = host.stdout.pipeThrough(new TextDecoderStream()).pipeThrough(
    new TextLineStream(),
  ).getReader();
  const port = Number((await lines.read()).value?.split(" ").at(-1));
  const open = (name: string) =>
    connectRoom(folder + "/" + name + ".invite", "127.0.0.1", port);
  const stop = async () => {
    host.kill();
    await host.status;
    await lines.cancel();
  };
  try {
    const a = await open("randall"), b = await open("dan");
    return {
      a,
      b,
      open,
      async close() {
        await a.close();
        await b.close();
        await stop();
      },
    };
  } catch (e) {
    await stop();
    throw e;
  }
}
