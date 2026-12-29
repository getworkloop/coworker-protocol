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
  close() {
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
        ? { name: value }
        : action === list
        ? {}
        : { graphRef: value }),
    });
    if (!session.grants().includes(action)) throw Error("Denied");
    return { rows, invitation };
  }
}
