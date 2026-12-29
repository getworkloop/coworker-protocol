import service from "./service.generated.json" with { type: "json" };

export function endpoint(args: string[], addresses: string[]) {
  if (args.length === 0) return [service.loopback, service.port];
  if (
    args.length === 1 && /^[0-9]{1,5}$/.test(args[0]) &&
    Number(args[0]) <= 65535
  ) {
    return [service.loopback, args[0]];
  }
  if (args.length !== 2 || args[0] !== "--private") {
    throw Error(
      "Expected [port], --private IPv4, status or desktop-invite MEMBER",
    );
  }
  const ip = args[1];
  const parts = ip.split(".");
  const [a, b] = parts.map(Number);
  if (
    parts.length !== 4 ||
    !parts.every((p) => /^(0|[1-9][0-9]{0,2})$/.test(p) && Number(p) <= 255) ||
    !(a === 10 || (a === 172 && b >= 16 && b <= 31) ||
      (a === 192 && b === 168)) ||
    !addresses.includes(ip)
  ) {
    throw Error("Expected an assigned RFC 1918 IPv4 address");
  }
  return [ip, service.privatePort];
}

async function desktopInvite(member: string) {
  if (!/^[a-z][a-z0-9_-]*$/.test(member)) throw Error("Invalid member");
  const ticket = JSON.parse(
    Deno.readTextFileSync(`${service.room}/${member}.invite`),
  );
  if (!ticket.cert || !ticket.token) throw Error("Incomplete invitation");
  const { printData } = await import(
    new URL("wire.ts", new URL(service.entry, import.meta.url)).href
  );
  const copy = {
    host: service.loopback,
    port: Number(service.desktopPort),
    cert: ticket.cert,
    token: ticket.token,
  };
  Deno.writeTextFileSync(`${member}.desktop.invite`, printData(copy), {
    createNew: true,
    mode: 0o600,
  });
}

// Advertising a public endpoint never changes the private listener.
export function advertised(args: string[]) {
  if (args.length === 2) return [service.loopback, service.desktopPort];
  const [, , flag, host, port] = args;
  if (
    args.length !== 5 || flag !== "--advertise" ||
    !/^[a-zA-Z0-9.:-]{1,253}$/.test(host) ||
    !/^[1-9][0-9]{0,4}$/.test(port) || Number(port) > 65535
  ) {
    throw Error("Expected --private IPv4 [--advertise HOST PORT]");
  }
  return [host, port];
}

if (import.meta.main) {
  if (Deno.args[0] === "--register" || Deno.args[0] === "--account") {
    const [op, name, port] = Deno.args;
    const state = Deno.statSync(".");
    if (state.uid !== Deno.uid() || (state.mode! & 0o077)) {
      throw Error("Expected private account directory");
    }
    const { register, account } = await import(
      new URL("projects.ts", new URL(service.entry, import.meta.url)).href
    );
    if (op === "--register") {
      register(name, Number(port));
    } else {
      const bound = account(name);
      Deno.mkdirSync(name, { recursive: true, mode: 0o700 });
      Deno.env.set("TEAMWORKLOOP_ACCOUNT", name);
      try {
        Deno.statSync(name + "/room/graph-base");
      } catch (error) {
        if (!(error instanceof Deno.errors.NotFound)) throw error;
        Deno.env.set(
          "TEAMWORKLOOP_GRAPH_BASE",
          "cwp://local.workloop/graphs/" + crypto.randomUUID(),
        );
      }
      Deno.args.splice(
        0,
        Deno.args.length,
        "chat",
        "host",
        name + "/room",
        "--bind",
        service.loopback,
        "--port",
        bound,
      );
      await import(new URL(service.entry, import.meta.url).href);
    }
  } else if (Deno.args.length === 2 && Deno.args[0] === "desktop-invite") {
    await desktopInvite(Deno.args[1]);
  } else {
    const manage = Deno.args[0] === "--manage";
    if (manage) {
      Deno.args.shift();
      Deno.env.set(
        "TEAMWORKLOOP_GRAPH_SERVER_DIR",
        `${Deno.cwd()}/${service.manager}`,
      );
      Deno.env.set("TEAMWORKLOOP_GRAPH_SERVER_PORT", service.firstChildPort);
    }
    const addresses = Deno.args[0] === "--private"
      ? Deno.networkInterfaces().map((item) => item.address)
      : [];
    const target = manage && Deno.args[0] === "--private"
      ? advertised(Deno.args)
      : undefined;
    if (target) Deno.args.splice(2);
    let [bind, port] = endpoint(Deno.args, addresses);
    if (target) {
      Deno.env.set("TEAMWORKLOOP_ROUTE_BIND", bind);
      Deno.env.set("TEAMWORKLOOP_ROUTE_PORT", port);
      Deno.env.set("TEAMWORKLOOP_ROUTE_HOST", target[0]);
      Deno.env.set("TEAMWORKLOOP_ROUTE_INVITE_PORT", target[1]);
      bind = service.loopback;
      port = service.managementPort;
    }
    Deno.args.splice(
      0,
      Deno.args.length,
      ...service.arguments,
      "--bind",
      bind,
      "--port",
      port,
    );
    await import(new URL(service.entry, import.meta.url).href);
  }
}
