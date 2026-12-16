import type { Capability } from "./mod.ts";

const sliceMs = 25;
const encoder = new TextEncoder();

// One outstanding read survives a deadline. Don't discard partial UTF-8 or
// consume the next line if the caller times out.
class Lines {
  reader: ReadableStreamDefaultReader<string>;
  buffer = "";
  eof = false;
  pending?: Pending<string[] | "eof">;
  constructor(stream: ReadableStream<Uint8Array>) {
    this.reader = stream.pipeThrough(
      new TextDecoderStream("utf-8", { fatal: true, ignoreBOM: true }),
    ).getReader();
  }
  async next(): Promise<string[] | "eof"> {
    // A timed-out caller may never poll again. Bound the outstanding read
    // here, before the bridge has a complete line to serialize.
    const parts: string[] = [];
    let bytes = 0;
    while (true) {
      if (!this.buffer) {
        if (this.eof) return parts.length ? [parts.join("")] : "eof";
        const chunk = await this.reader.read();
        if (chunk.done) {
          this.eof = true;
          continue;
        }
        this.buffer = chunk.value;
      }
      const end = this.buffer.indexOf("\n");
      const part = end < 0 ? this.buffer : this.buffer.slice(0, end + 1);
      this.buffer = end < 0 ? "" : this.buffer.slice(end + 1);
      bytes += encoder.encode(part).length;
      if (bytes > 1024 * 1024) {
        this.buffer = "";
        await this.reader.cancel();
        throw new Error("Subprocess line exceeds 1 MiB");
      }
      parts.push(part);
      if (end >= 0) return [parts.join("")];
    }
  }
  async read(ms: string) {
    const limit = ms === "" ? Infinity : Number(ms);
    if (limit <= 0) return "timeout";
    this.pending ??= new Pending(this.next());
    const result = await this.pending.poll(limit);
    if (result === "pending") return limit <= sliceMs ? "timeout" : "pending";
    this.pending = undefined;
    return result;
  }
}

// A single listener survives repeated scheduler slices. Racing the same
// promise over and over would accumulate handlers for the life of a pipe.
class Pending<T> {
  #wake?: () => void;
  #ready = false;
  #work: Promise<T>;
  constructor(work: Promise<T>) {
    this.#work = work;
    const done = () => {
      this.#ready = true;
      this.#wake?.();
    };
    work.then(done, done);
  }
  async poll(limit = Infinity): Promise<T | "pending"> {
    if (!this.#ready) {
      await new Promise<void>((resolve) => {
        const timer = setTimeout(resolve, Math.min(sliceMs, limit));
        this.#wake = () => {
          clearTimeout(timer);
          resolve();
        };
      });
      this.#wake = undefined;
    }
    return this.#ready ? this.#work : "pending";
  }
}

type Child = {
  process: Deno.ChildProcess;
  status: string;
  exit: Pending<void>;
};
type Writer = WritableStreamDefaultWriter<Uint8Array>;

/** Create one host per evaluator. The caller approves the exact executable and argv. */
export function denoSubprocessHost(
  allow: (program: string, args: readonly string[]) => boolean,
): Capability {
  const children = new Map<string, Child>();
  const pipes = new Map<string, Lines | Writer>();
  let serial = 0;
  let closed = false;
  function pipe(stream: Lines | Writer) {
    const id = String(++serial);
    pipes.set(id, stream);
    return id;
  }
  function start(modes: string[], program: string, args: string[]) {
    if (!program || allow(program, args) !== true) {
      throw new Error("subprocess launch denied");
    }
    const [stdout, stdin, stderr] = modes.map((mode) => {
      if (mode === "pipe") return "piped";
      if (mode === "inherit") return "inherit";
      throw new Error("invalid pipe mode");
    });
    const process = new Deno.Command(program, { args, stdout, stdin, stderr })
      .spawn();
    const id = String(++serial);
    const exit = new Pending(process.status.then((s) => {
      child.status = String(s.code);
    }));
    const child: Child = { process, status: "running", exit };
    children.set(id, child);
    return [
      id,
      stdout === "piped" ? pipe(new Lines(process.stdout)) : "",
      stdin === "piped" ? pipe(process.stdin.getWriter()) : "",
      stderr === "piped" ? pipe(new Lines(process.stderr)) : "",
    ];
  }
  async function dispatch(request: unknown) {
    if (closed) throw new Error("subprocess host closed");
    if (
      !Array.isArray(request) || !request.every((x) => typeof x === "string")
    ) throw new Error("invalid subprocess request");
    const [op, id, value] = request;
    if (op === "start") {
      return start(request.slice(1, 4), request[4], request.slice(5));
    }
    const stream = pipes.get(id);
    if (stream) {
      if (op === "read-line" && stream instanceof Lines) {
        return await stream.read(value);
      }
      if (op === "write" && !(stream instanceof Lines)) {
        return await stream.write(encoder.encode(value));
      }
      if (op === "close") {
        pipes.delete(id);
        if (stream instanceof Lines) await stream.reader.cancel();
        else await stream.close();
        return;
      }
      throw new Error("invalid pipe operation");
    }
    const child = children.get(id);
    if (!child) throw new Error("unknown subprocess handle");
    switch (op) {
      case "status":
        return child.status;
      case "kill":
        if (value !== "SIGKILL" && value !== "SIGINT") {
          throw new Error("invalid signal");
        }
        if (child.status === "running") kill(child.process, value);
        return;
      case "wait":
        return (await child.exit.poll()) === "pending" ? "pending" : "done";
      default:
        throw new Error("invalid process operation");
    }
  }
  function kill(process: Deno.ChildProcess, signal: Deno.Signal) {
    try {
      process.kill(signal);
    } catch (e) {
      if (!(e instanceof Deno.errors.NotFound)) throw e;
    }
  }
  async function close() {
    closed = true;
    const exits = [...children.values()].map(({ process, status }) => {
      if (status === "running") kill(process, "SIGKILL");
      return process.status;
    });
    await Promise.allSettled(
      [...pipes.values()].map((p) =>
        p instanceof Lines ? p.reader.cancel() : p.abort()
      ),
    );
    await Promise.all(exits);
    children.clear();
    pipes.clear();
  }
  return Object.assign(dispatch, { close });
}
