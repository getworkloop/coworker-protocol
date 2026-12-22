import { strict as assert } from "node:assert";
import { TextLineStream } from "jsr:@std/streams@1/text-line-stream";
import { printValue, readCall } from "./wire.ts";

const base = "cwp://com.example/graphs/g7";
const reply = { ref: base + "/messages/42", text: "Same reply" };
const root = new URL("../../", import.meta.url);
type Reader = (path: string) => Promise<typeof reply>;

function bind(alias: string, canonical: string, read: Reader) {
  return async (name: string) => {
    const prefix = [alias, canonical].find((p) => name.startsWith(p + "/"));
    if (!prefix) throw Error("Unknown binding");
    const path = name.slice(prefix.length + 1);
    const match = /^messages\/([1-9]\d*)$/.exec(path);
    if (!match || !Number.isSafeInteger(Number(match[1]))) {
      throw Error("Invalid path");
    }
    const message = await read(path);
    if (message.ref !== canonical + "/" + path) throw Error("Wrong message");
    return message;
  };
}

async function run(read: Reader) {
  const resolve = bind("~randall", base, read);
  await assert.rejects(resolve("~unknown/messages/42"), /Unknown binding/);
  await assert.rejects(resolve("~randall/../messages/42"), /Invalid path/);
  const program = new Deno.Command(
    new URL("projects/rbel-log/target/debug/rbel-log", root),
    {
      cwd: root,
      args: [":memory:", "areas/cwr/message-ref-check.rbel.md"],
      stdin: "piped",
      stdout: "piped",
      stderr: "inherit",
    },
  ).spawn();
  const writer = program.stdin.getWriter();
  const calls: string[] = [];
  try {
    for await (
      const line of program.stdout.pipeThrough(new TextDecoderStream())
        .pipeThrough(new TextLineStream())
    ) {
      const [op, name] = readCall(line);
      assert.equal(op, "read-message");
      assert(typeof name === "string");
      calls.push(name);
      const result = await resolve(name);
      assert.deepEqual(result, reply);
      await writer.write(new TextEncoder().encode(printValue(result) + "\n"));
    }
    assert((await program.status).success);
    assert.deepEqual(calls, ["~randall/messages/42", reply.ref]);
  } finally {
    await writer.close().catch(() => {});
    await program.status;
  }
}
await run((path) => {
  assert.equal(path, "messages/42");
  return Promise.resolve(reply);
});
const dir = await Deno.makeTempDir();
try {
  const cert = dir + "/cert", key = dir + "/key";
  await Deno.writeTextFile(
    dir + "/openssl.cnf",
    "[req]\ndistinguished_name=dn\n[dn]\n[server]\nsubjectAltName=IP:127.0.0.1\n",
  );
  assert(
    (await new Deno.Command("openssl", {
      args: [
        "req",
        "-x509",
        "-newkey",
        "rsa:2048",
        "-nodes",
        "-days",
        "1",
        "-subj",
        "/CN=localhost",
        "-config",
        dir + "/openssl.cnf",
        "-extensions",
        "server",
        "-keyout",
        key,
        "-out",
        cert,
      ],
      stderr: "piped",
    }).output()).success,
  );
  const pem = await Deno.readTextFile(cert);
  let reads = 0;
  const server = Deno.serve({
    hostname: "127.0.0.1",
    port: 0,
    cert: pem,
    key: await Deno.readTextFile(key),
    onListen() {},
  }, (request) => {
    assert.equal(new URL(request.url).pathname, "/graphs/g7/messages/42");
    reads++;
    return Response.json(reply);
  });
  const client = Deno.createHttpClient({ caCerts: [pem] });
  try {
    const target = "https://127.0.0.1:" + server.addr.port + "/graphs/g7/";
    await run(async (path) => {
      const response = await fetch(new URL(path, target), {
        client,
        redirect: "error",
      });
      assert(response.ok);
      return await response.json();
    });
    assert.equal(reads, 2);
  } finally {
    client.close();
    await server.shutdown();
  }
} finally {
  await Deno.remove(dir, { recursive: true });
}
console.log(
  "Local and HTTPS reads agree. No transport reference reached either adapter.",
);
