// The host sends one store command at a time. Keep only its name, never
// the serialized command, arguments, or reply.
let sampled = false;

async function sample(pid: number) {
  const dir = await Deno.makeTempDir({ prefix: "workloop-store-" });
  const path = dir + "/sample.txt";
  try {
    const child = new Deno.Command("/usr/bin/sample", {
      args: [String(pid), "1", "10", "-file", path],
      stdin: "null",
      stdout: "null",
      stderr: "null",
    }).spawn();
    const deadline = setTimeout(() => {
      try {
        child.kill("SIGKILL");
      } catch { /* already exited */ }
    }, 15000);
    try {
      if (!(await child.status).success || !(await Deno.stat(path)).size) {
        throw Error("No sample");
      }
      return path;
    } finally {
      clearTimeout(deadline);
    }
  } catch (error) {
    await Deno.remove(dir, { recursive: true });
    throw error;
  }
}

export function watchStore(operation: string, pid: number) {
  const start = performance.now();
  const fields = { operation, pid };
  function log(event: string, path?: string) {
    console.error(JSON.stringify({
      time: new Date().toISOString(),
      event,
      ...fields,
      elapsedMs: Math.round(performance.now() - start),
      path,
    }));
  }
  return setTimeout(() => {
    log("slow_store");
    if (
      sampled || Deno.build.os !== "darwin" ||
      Deno.env.get("TEAMWORKLOOP_STORE_SAMPLE") !== "1"
    ) return;
    sampled = true;
    sample(pid).then(
      (path) => log("store_sample", path),
      () => log("store_sample_failed"),
    );
  }, 10000);
}
