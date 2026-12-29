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

function desktopInvite(member: string) {
  if (!/^[a-z][a-z0-9_-]*$/.test(member)) throw Error("Invalid member");
  const ticket = JSON.parse(
    Deno.readTextFileSync(`${service.room}/${member}.invite`),
  );
  if (!ticket.cert || !ticket.token) throw Error("Incomplete invitation");
  const copy = {
    ...ticket,
    host: service.loopback,
    port: Number(service.desktopPort),
  };
  Deno.writeTextFileSync(`${member}.desktop.invite`, JSON.stringify(copy), {
    createNew: true,
    mode: 0o600,
  });
}

if (import.meta.main) {
  if (Deno.args.length === 2 && Deno.args[0] === "desktop-invite") {
    desktopInvite(Deno.args[1]);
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
    let [bind, port] = endpoint(Deno.args, addresses);
    if (manage && Deno.args[0] === "--private") {
      Deno.env.set("TEAMWORKLOOP_ROUTE_BIND", bind);
      Deno.env.set("TEAMWORKLOOP_ROUTE_PORT", port);
      Deno.env.set("TEAMWORKLOOP_ROUTE_HOST", service.loopback);
      Deno.env.set("TEAMWORKLOOP_ROUTE_INVITE_PORT", service.desktopPort);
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
