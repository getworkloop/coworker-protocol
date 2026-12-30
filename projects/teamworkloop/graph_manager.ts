import { inventory } from "./existing_graph.ts";
// One local manager per private directory. Only the delivery host gets the socket.
import { printValue, readCall } from "./wire.ts";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { TextLineStream } from "jsr:@std/streams@1/text-line-stream";
import { parseBusiness, type Setup } from "./customer_setup.ts";

const roles = [
  [
    "C",
    "Operations",
    "Keep the service running. Coordinate setup and support.",
  ],
  [
    "B",
    "Product",
    "Build and improve the product. Keep product briefs and deliverables here.",
  ],
  ["A", "Delivery", "Deliver the service to the customer's users."],
] as const;
type Customer = Setup & { id: string; port: number };
type Viewer = (
  root: string,
  hosts: string[],
) => (r: Request) => Promise<Response>;
type Config = {
  root: string;
  bind: string;
  hostname: string;
  firstPort: number;
  viewer: Viewer;
};
function hasBrief(files: string) {
  try {
    return Deno.lstatSync(join(files, "brief.md")).isFile;
  } catch {
    return false;
  }
}
function atomic(path: string, text: string) {
  const tmp = path + "." + crypto.randomUUID();
  Deno.writeTextFileSync(tmp, text, { createNew: true, mode: 0o600 });
  Deno.renameSync(tmp, path);
}
function seed(path: string, text: string) {
  try {
    Deno.lstatSync(path);
  } catch (e) {
    if (!(e instanceof Deno.errors.NotFound)) throw e;
    atomic(path, text);
  }
}
function launch(
  { parent, files, base, url, port }: {
    parent: string;
    files: string;
    base: string;
    url: string;
    port: number;
  },
  bind: string,
) {
  return startHost(bind, port, [
    "host",
    join(parent, "room"),
    "--assistant",
    "--bind",
    bind,
    "--port",
    String(port),
  ], {
    TEAMWORKLOOP_GRAPH_BASE: base,
    TEAMWORKLOOP_INVITE_HOST: new URL(url).hostname,
    TEAMWORKLOOP_CODEX_WORKSPACE: files,
    TEAMWORKLOOP_SHARED_FILES_URL: url,
  });
}

export async function startHost(
  bind: string,
  port: number,
  args: string[],
  env: Record<string, string>,
  recovery?: Promise<void> | "replay",
) {
  const app = import.meta.dirname!;
  const child = new Deno.Command(Deno.execPath(), {
    cwd: join(app, "../.."),
    args: ["run", "-A", join(app, "io.ts"), "chat", ...args],
    env: {
      TEAMWORKLOOP_SETUP_SOCKET: "",
      TEAMWORKLOOP_SETUP_OPERATORS: "",
      ...env,
    },
    stdout: "piped",
    stderr: "inherit",
  }).spawn();
  const lines = child.stdout.pipeThrough(new TextDecoderStream()).pipeThrough(
    new TextLineStream(),
  ).getReader();
  const stop = async () => {
    try {
      child.kill();
    } catch { /*exited*/ }
    await child.status;
  };
  // A restored log may need the full replay window used by switch.py.
  if (recovery !== "replay") void recovery?.then(stop);
  const deadline = setTimeout(() => void stop(), recovery ? 1_200_000 : 45_000);
  try {
    const first = await lines.read();
    if (first.value !== "Listening on " + bind + " " + port) {
      throw Error("Host did not start at " + bind + ":" + port);
    }
    // Keep consuming ordinary host output so the pipe never blocks a busy graph.
    void (async () => {
      while (!(await lines.read()).done) { /* discard */ }
    })().catch(() => {});
    return { stop, exited: child.status };
  } catch (e) {
    await stop();
    throw e;
  } finally {
    clearTimeout(deadline);
  }
}

export class Manager {
  private running = new Map<
    string,
    { server: Deno.HttpServer; stop: () => Promise<void> }
  >();
  private states = new Map<string, string>();
  private saved: Customer[] = [];
  private pending = Promise.resolve();
  constructor(private config: Config) {}
  // Use the same port pairs and graph IDs for startup, inventory and retries.
  private graphs(customer: Customer) {
    return roles.map(([key, role, purpose], i) => {
      const id = customer.id + "-" + key.toLowerCase();
      const port = customer.port + 2 * i;
      const parent = join(this.config.root, id);
      return {
        key,
        role,
        purpose,
        id,
        port,
        parent,
        files: join(parent, "files"),
        url: "http://" + this.config.hostname + ":" + (port + 1) + "/",
        base: "cwp://com.teamworkloop.graphs/graphs/" + id,
      };
    });
  }
  list() {
    return this.saved.map((customer) => ({
      id: customer.id,
      business: customer.business,
      graphs: this.graphs(customer).map((
        { id, key, role, files, url, base, port },
      ) => ({
        id: base,
        key,
        role,
        port,
        state: this.running.has(id)
          ? "running"
          : this.states.get(id) ?? "pending",
        files: url,
        hasBrief: key === "B" && hasBrief(files),
      })),
    }));
  }
  private async ensure(customer: Customer) {
    const { hostname, bind, viewer } = this.config;
    const links: string[] = [];
    const failed: string[] = [];
    for (const graph of this.graphs(customer)) {
      const { key, role, purpose, id, port, files, url, base } = graph;
      if (!this.running.has(id)) {
        this.states.set(id, "starting");
        try {
          Deno.mkdirSync(files, { recursive: true, mode: 0o700 });
          seed(
            join(files, "INTENT.md"),
            "# " + customer.business + " · " + key + " · " + role + "\n\n" +
              purpose +
              "\n\n[Shared files](./)\n\n## Connect in Desktop\n\nUse your private invitation with host `" +
              hostname + "` and port `" + port + "`.\n\nGraph ID `" + base +
              "`\n",
          );
          const handle = viewer(Deno.realPathSync(files), [
            new URL(url).host,
            bind + ":" + (port + 1),
          ]);
          const server = Deno.serve({
            hostname: bind,
            port: port + 1,
            onListen() {},
          }, handle);
          try {
            const host = await launch(graph, bind);
            const entry = { server, stop: host.stop };
            this.running.set(id, entry);
            void host.exited.then(async () => {
              if (this.running.get(id) === entry) {
                this.running.delete(id);
                this.states.set(id, "stopped");
                await server.shutdown();
              }
            });
          } catch (e) {
            await server.shutdown();
            throw e;
          }
        } catch (e) {
          console.error(
            "Could not start",
            id,
            e instanceof Error ? e.message : "startup failure",
          );
          this.states.set(
            id,
            e instanceof Deno.errors.AddrInUse ? "port_busy" : "failed",
          );
          failed.push(key);
          continue;
        }
      }
      links.push(
        key + " · [" + role + "](" + url + "INTENT.md) · [Files](" + url +
          ") · " + hostname + ":" + port + " · " + base,
      );
    }
    if (failed.length) {
      return "Setup incomplete at " + failed.join(", ") +
        ". Retry the same request to resume. Existing graphs are preserved.\n\n" +
        links.join("\n\n");
    }
    return customer.business +
      " — three graphs running. Use your own invitation to join.\n\n" +
      links.join("\n\n");
  }
  async restore() {
    const path = join(this.config.root, "customers.json");
    try {
      this.saved = JSON.parse(Deno.readTextFileSync(path));
    } catch (e) {
      if (!(e instanceof Deno.errors.NotFound)) throw e;
    }
    for (const customer of this.saved) await this.ensure(customer);
  }
  setup(input: Setup | { id: string } | null) {
    const task = this.pending.then(async () => {
      if (!input) {
        return { error: "invalid", message: "Invalid business name." };
      }
      let record: Customer | undefined;
      if ("id" in input) {
        record = this.saved.find((c) => c.id === input.id);
        if (!record) return { error: "invalid", message: "Unknown customer" };
      } else {
        const name = input.business.toLowerCase();
        record = this.saved.find((c) => c.business.toLowerCase() === name);
        if (!record) {
          const port = this.config.firstPort + this.saved.length * 6;
          if (port + 5 > 65535) throw Error("No graph ports available");
          record = { ...input, id: crypto.randomUUID(), port };
          const next = [...this.saved, record];
          atomic(
            join(this.config.root, "customers.json"),
            JSON.stringify(next) + "\n",
          );
          this.saved = next;
        }
      }
      return { id: record.id, message: await this.ensure(record) };
    });
    this.pending = task.then(() => {}, () => {});
    return task;
  }
  async close() {
    await this.pending;
    const all = [...this.running.values()];
    this.running.clear();
    await Promise.all(
      all.flatMap((entry) => [entry.stop(), entry.server.shutdown()]),
    );
  }
}
async function handle(conn: Deno.UnixConn, manager: Manager) {
  try {
    const reader = conn.readable.pipeThrough(new TextDecoderStream())
      .pipeThrough(new TextLineStream()).getReader();
    const [op, ...args] = readCall((await reader.read()).value ?? "");
    const [value] = args;
    let result: unknown;
    if (op === "list" && !args.length) {
      result = { customers: manager.list() };
    } else if (args.length !== 1 || typeof value !== "string") {
      result = { error: "invalid" };
    } else if (op === "setup") {
      result = await manager.setup(parseBusiness(value));
    } else if (op === "retry" && value) {
      result = await manager.setup({ id: value });
    } else result = { error: "invalid" };
    await conn.writable.getWriter().write(
      new TextEncoder().encode(printValue(result) + "\n"),
    );
  } finally {
    try {
      conn.close();
    } catch { /* client disconnected */ }
  }
}
// Adopt existing rooms separately from customer provisioning. If any host
// exits, let the service supervisor restart the group from its registrations.
async function adopt(paths: string[]) {
  const graphs = inventory(paths, Deno.env.get("TEAMWORKLOOP_CODEX_HOME"));
  const hosts: Awaited<ReturnType<typeof startHost>>[] = [];
  const shutdown = Promise.withResolvers<void>();
  let stopping = false, failed = false;
  const stop = () => {
    stopping = true;
    shutdown.resolve();
  };
  Deno.addSignalListener("SIGTERM", stop);
  Deno.addSignalListener("SIGINT", stop);
  try {
    for (const graph of graphs) {
      if (stopping) break;
      const host = await startHost("127.0.0.1", graph.port, ["existing"], {
        TEAMWORKLOOP_EXISTING: JSON.stringify(graph),
        TEAMWORKLOOP_SHARED_FILES_URL: "",
      }, shutdown.promise);
      hosts.push(host);
      void host.exited.then(() => {
        if (!stopping) {
          failed = true;
          stop();
        }
      });
    }
    if (!stopping) {
      console.log(
        "Ready " +
          JSON.stringify(graphs.map(({ base, port }) => ({ id: base, port }))),
      );
    }
    await shutdown.promise;
    if (failed) throw Error("Existing graph stopped");
  } catch (error) {
    // A requested stop closes the startup pipe before its listening banner.
    if (!stopping || failed) throw error;
  } finally {
    stop();
    await Promise.all(hosts.map((h) => h.exited));
  }
}

if (import.meta.main) {
  Deno.umask(0o077);
  if (Deno.args[0] === "existing") {
    await adopt(Deno.args.slice(1));
    Deno.exit(0);
  }
  const [dir, viewerPath, first, bind = "127.0.0.1", hostname = bind] =
    Deno.args;
  const firstPort = Number(first);
  if (
    !dir?.startsWith("/") || !viewerPath?.startsWith("/") ||
    !Number.isInteger(firstPort) || firstPort < 1024 || firstPort > 65530 ||
    !/^[a-z0-9][a-z0-9.-]*$/i.test(hostname) ||
    !/^\d+\.\d+\.\d+\.\d+$/.test(bind) || bind === "0.0.0.0" ||
    !Deno.env.get("TEAMWORKLOOP_CODEX_HOME")?.startsWith("/")
  ) {
    throw Error(
      "Expected private root, viewer module, first port, optional bind IPv4 and hostname, and a configured Codex home",
    );
  }
  Deno.mkdirSync(dir, { recursive: true, mode: 0o700 });
  const root = Deno.realPathSync(dir);
  if (Deno.statSync(root).mode! & 0o077) throw Error("Use a private directory");
  using lock = Deno.openSync(join(root, "manager.lock"), {
    write: true,
    create: true,
  });
  if (!lock.tryLockSync(true)) throw Error("Manager already running");
  const addressFile = join(root, "network.json");
  const address = JSON.stringify({ bind, hostname, firstPort });
  seed(addressFile, address);
  if (Deno.readTextFileSync(addressFile) !== address) {
    throw Error(
      "Existing customers require the original hostname, address and port range",
    );
  }
  const path = join(root, "setup.sock");
  if (new TextEncoder().encode(path).length >= 104) {
    throw Error("Use a shorter manager directory");
  }
  try {
    if (Deno.lstatSync(path).isSocket) Deno.removeSync(path);
  } catch (e) {
    if (!(e instanceof Deno.errors.NotFound)) throw e;
  }
  const { viewer } = await import(pathToFileURL(viewerPath).href);
  const manager = new Manager({ root, bind, hostname, firstPort, viewer });
  const listener = Deno.listen({ transport: "unix", path });
  const stop = () => listener.close();
  Deno.addSignalListener("SIGTERM", stop);
  Deno.addSignalListener("SIGINT", stop);
  try {
    await manager.restore();
    console.log("Ready " + path);
    for await (const conn of listener) {
      void handle(conn, manager).catch((e) => console.error(e.message));
    }
  } finally {
    await manager.close();
  }
  Deno.exit(0);
}
