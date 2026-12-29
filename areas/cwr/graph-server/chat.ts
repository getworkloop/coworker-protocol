import { printData } from "../../../projects/teamworkloop/wire.ts";
import { listenRoutes } from "./route.ts";
import {
  create,
  GraphServer,
  list,
  type Session,
  start,
  stop,
} from "./server.ts";

const actions = [create, list, start, stop] as const;

// The host owns this directory. Replace grants.json atomically to revoke
// without requiring a reconnect. A broken or missing policy grants nothing.
export class GraphChat {
  private server: GraphServer;
  constructor(private root: string, firstPort: number, private graph: string) {
    this.server = new GraphServer(root, firstPort);
  }

  restore() {
    return this.server.restore();
  }
  private stopRouting?: () => void;
  private endpoint?: { host: string; port: number };

  private routed(invitation: string, route: string) {
    const { cert, token, host, port } = JSON.parse(invitation);
    return printData({
      ...(this.endpoint ?? { host, port }),
      route: this.endpoint ? route : undefined,
      cert,
      token,
    });
  }

  listen(bind: string, port: number, room: string) {
    const host = Deno.env.get("TEAMWORKLOOP_ROUTE_HOST");
    if (host === undefined) return;
    const external = Number(Deno.env.get("TEAMWORKLOOP_ROUTE_PORT") ?? 18400);
    const advertised = Number(
      Deno.env.get("TEAMWORKLOOP_ROUTE_INVITE_PORT") ?? external,
    );
    if (
      !Number.isInteger(advertised) || advertised < 1 || advertised > 65535 ||
      bind !== "127.0.0.1" || !/^[a-zA-Z0-9.:-]{1,253}$/.test(host) ||
      !Number.isInteger(external) || external < 1024 || external > 65535
    ) {
      throw Error("Expected loopback management and a valid Desktop endpoint");
    }
    this.endpoint = { host, port: advertised };
    const invite = this.routed(
      Deno.readTextFileSync(room + "/randall.invite"),
      this.graph,
    );
    this.stopRouting = listenRoutes(
      Deno.env.get("TEAMWORKLOOP_ROUTE_BIND") ?? "127.0.0.1",
      external,
      (id) => id === this.graph ? port : this.server.activePort(id),
    );
    const temp = Deno.makeTempFileSync({ dir: this.root });
    Deno.writeTextFileSync(temp, invite);
    Deno.renameSync(temp, this.root + "/Management.workloopgraph");
  }

  close() {
    this.stopRouting?.();
    return this.server.close();
  }

  private grants(member: string) {
    try {
      const policy = JSON.parse(
        Deno.readTextFileSync(this.root + "/grants.json"),
      );
      const allowed = Object.hasOwn(policy, member) && policy[member];
      if (Array.isArray(allowed)) {
        return actions.filter((a) => allowed.includes(a));
      }
    } catch { /* deny */ }
    return [];
  }

  async request(
    member: string,
    requestId: string,
    selector: string,
    value: string,
  ) {
    const action = actions.find((a) => a === selector);
    if (!action || (action === list && value !== "")) throw Error("Denied");
    let invitation: string | undefined;
    const session: Session = {
      principal: this.graph + "/members/" + member,
      grants: () => this.grants(member),
      deliver(bytes) {
        invitation = new TextDecoder().decode(bytes);
      },
    };
    const rows = await this.server.invoke(session, {
      requestId,
      action,
      ...(action === create
        ? {
          name: value,
          pack: value === "Playground" ? "playground" : "coworker-labs",
        }
        : action === list
        ? {}
        : { graphRef: value }),
    });
    if (!session.grants().includes(action)) throw Error("Denied");
    return {
      rows,
      invitation: invitation && this.routed(invitation, rows[0].id),
    };
  }
}
