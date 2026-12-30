import { connectRoom } from "./remote.ts";
import { TextLineStream } from "jsr:@std/streams@1/text-line-stream";

export async function startTestRoom(
  root: string,
  status: boolean | "control" = false,
  diagnostic?: (line: string) => void,
  resume = true,
  coordination = true,
  prototypeWatch = false,
) {
  const folder = root + "/room";
  Deno.writeTextFileSync(
    root + "/codex",
    `#!/bin/sh
exec deno run -A "${import.meta.dirname}/fake_codex.ts" "$@" ${
      Deno.env.get("TEAMWORKLOOP_INTENTS") === "1" ? "--intents" : ""
    }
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
      ...(prototypeWatch ? ["--prototype-watch"] : []),
      ...(coordination ? [] : ["--no-coordination"]),
      ...(resume ? [] : ["--no-resume-prototype"]),
      ...(status === "control" ? ["--control"] : status ? ["--status"] : []),
    ],
    env: {
      TEAMWORKLOOP_CODEX_HOME: root,
      ...(diagnostic ? {} : { TEAMWORKLOOP_MENTION_TIMING: "0" }),
      PATH: root + ":" + Deno.env.get("PATH"),
    },
    stdout: "piped",
    stderr: diagnostic ? "piped" : "inherit",
  }).spawn();
  const drain = diagnostic && host.stderr.pipeThrough(new TextDecoderStream())
    .pipeThrough(new TextLineStream()).pipeTo(
      new WritableStream({ write: diagnostic }),
    );
  const lines = host.stdout.pipeThrough(new TextDecoderStream()).pipeThrough(
    new TextLineStream(),
  ).getReader();
  const port = Number((await lines.read()).value?.split(" ").at(-1));
  const open = (name: string) =>
    connectRoom(folder + "/" + name + ".invite", "127.0.0.1", port);
  const stop = async () => {
    host.kill();
    await host.status;
    await drain;
    await lines.cancel();
  };
  try {
    const a = await open("randall"), b = await open("dan");
    return {
      hostPid: host.pid,
      a,
      b,
      open,
      port,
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

export async function dialDesktop(root: string, port: number, name: string) {
  const encode = (s: string) => new TextEncoder().encode(s);
  const ticket = (name: string) =>
    JSON.parse(Deno.readTextFileSync(root + "/room/" + name + ".invite"));
  const { cert, token } = ticket(name);

  const socket = await Deno.startTls(
    await Deno.connect({ hostname: "127.0.0.1", port }),
    { hostname: "launch.local", caCerts: [cert] },
  );
  const reader = socket.readable.pipeThrough(new TextDecoderStream())
    .pipeThrough(new TextLineStream()).getReader();
  const send = async (line: string) => {
    let data = encode(line + "\n");
    while (data.length) data = data.subarray(await socket.write(data));
  };
  await send("resume-v1 " + token + " -");
  async function next() {
    const { value } = await reader.read();
    if (value === undefined) throw Error("closed");
    return JSON.parse(value);
  }
  return { next, send, close: () => socket.close() };
}
