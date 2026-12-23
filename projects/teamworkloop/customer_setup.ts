// Deterministic command in the authenticated delivery graph, never a model tool.
import { readValue, storeCommand } from "./wire.ts";
import { TextLineStream } from "jsr:@std/streams@1/text-line-stream";
export const usage =
  "Use @assistant set up customer <business> without attachments.";
export type Setup = { business: string };
export function parseSetup(text: string): Setup | null {
  const match = /^@assistant set up customer ([^|\r\n]+)$/i.exec(
    text.trim(),
  );
  return match ? parseBusiness(match[1]) : null;
}

export function parseBusiness(value: string): Setup | null {
  if (/[\r\n]/.test(value)) return null;
  const business = value.trim().normalize("NFC").replace(/ +/g, " ");
  if (
    !/^[\p{L}\p{N}][\p{L}\p{M}\p{N} .&'’()_-]{0,95}$/u.test(business)
  ) return null;
  return { business };
}

export function setupOperator(name: string) {
  return !!Deno.env.get("TEAMWORKLOOP_SETUP_SOCKET") &&
    !!Deno.env.get("TEAMWORKLOOP_SETUP_OPERATORS")?.split(",").includes(name);
}
type ManagerRequest = ["message", string] | ["list"] | [
  "setup" | "retry",
  string,
];

// Restore Desktop objects only at the fields that hold records. An empty
// customer list stays a list, and graph titles and URLs stay text.
type Fields = [string, unknown][];
function desktopReply(line: string) {
  const reply = Object.fromEntries(readValue<Fields>(line));
  if (Array.isArray(reply.customers)) {
    reply.customers = reply.customers.map((fields: Fields) => {
      const customer = Object.fromEntries(fields);
      if (!Array.isArray(customer.graphs)) throw Error("Missing graphs");
      customer.graphs = customer.graphs.map((graph: Fields) =>
        Object.fromEntries(graph)
      );
      return customer;
    });
  }
  return reply;
}

export function managerRequest(
  socket: string,
  request: ["message", string],
): Promise<string>;
export function managerRequest(
  socket: string,
  request: ManagerRequest,
): Promise<string | Record<string, unknown>>;
export async function managerRequest(socket: string, request: ManagerRequest) {
  const connection = await Deno.connect({ transport: "unix", path: socket });
  const deadline = setTimeout(() => {
    try {
      connection.close();
    } catch { /*closed*/ }
  }, 120_000);
  try {
    const writer = connection.writable.getWriter();
    await writer.write(new TextEncoder().encode(storeCommand(request) + "\n"));
    const lines = connection.readable.pipeThrough(new TextDecoderStream())
      .pipeThrough(new TextLineStream()).getReader();
    const line = (await lines.read()).value;
    if (!line) throw Error("No manager response");
    if (request[0] !== "message") return desktopReply(line);
    const message = readValue(line);
    if (typeof message !== "string") throw Error("Expected a setup message");
    return message;
  } finally {
    clearTimeout(deadline);
    try {
      connection.close();
    } catch { /*closed*/ }
  }
}
