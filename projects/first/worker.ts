// Exactly one command can be evaluating against the journal at a time.
// An aborted transaction discards the disposable worker, never the log.
const encode = new TextEncoder();
export class Worker {
  child?: Deno.ChildProcess;
  input?: WritableStreamDefaultWriter<Uint8Array>;
  output?: AsyncGenerator<string>;
  pending = 0;
  tail = Promise.resolve();
  async exclusive<T>(operation: () => Promise<T>) {
    if (this.pending >= 32) throw Error("Queue full");
    this.pending++;
    const task = this.tail.then(operation);
    this.tail = task.then(() => {}, () => {}).finally(() => this.pending--);
    return await task;
  }
  reset() {
    try {
      this.child?.kill("SIGKILL");
    } catch { /* already closed */ }
    this.child = undefined;
  }
  async evaluate(
    graph: string,
    base: number,
    events: string[][],
    view: string[],
  ) {
    let timer: ReturnType<typeof setTimeout> | undefined;
    try {
      // The first evaluation loads the runtime and builds its initial view.
      // On a cold lab VM this can take longer than the warm request limit.
      timer = setTimeout(() => this.reset(), this.child ? 60_000 : 180_000);
      if (!this.child) {
        this.child = new Deno.Command("./first-worker", {
          stdin: "piped",
          stdout: "piped",
          stderr: "null",
          clearEnv: true,
          env: { RBEL_BUILD_MODE: "planner" },
        }).spawn();
        this.input = this.child.stdin.getWriter();
        this.output = lines(this.child.stdout);
        if ((await this.output.next()).value !== "ready") {
          throw Error("Could not load first worker");
        }
      }
      await this.input!.write(
        encode.encode(JSON.stringify([graph, base, events, view]) + "\n"),
      );
      const { value, done } = await this.output!.next();
      if (done) throw Error("Graph evaluation failed");
      return JSON.parse(value) as string[];
    } catch (error) {
      this.reset();
      throw error;
    } finally {
      clearTimeout(timer);
    }
  }
}
async function* lines(stream: ReadableStream<Uint8Array<ArrayBuffer>>) {
  let buffer = "";
  for await (const part of stream.pipeThrough(new TextDecoderStream())) {
    buffer += part;
    let end;
    while ((end = buffer.indexOf("\n")) >= 0) {
      yield buffer.slice(0, end);
      buffer = buffer.slice(end + 1);
    }
  }
}
