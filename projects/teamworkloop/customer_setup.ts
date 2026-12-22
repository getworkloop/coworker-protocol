// Deterministic command in the authenticated delivery graph, never a model tool.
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
export async function managerRequest<T>(socket: string, text: unknown) {
  const connection = await Deno.connect({ transport: "unix", path: socket });
  const deadline = setTimeout(() => {
    try {
      connection.close();
    } catch { /*closed*/ }
  }, 120_000);
  try {
    const writer = connection.writable.getWriter();
    await writer.write(new TextEncoder().encode(JSON.stringify(text) + "\n"));
    const lines = connection.readable.pipeThrough(new TextDecoderStream())
      .pipeThrough(new TextLineStream()).getReader();
    const line = (await lines.read()).value;
    if (!line) throw Error("No manager response");
    return JSON.parse(line) as T;
  } finally {
    clearTimeout(deadline);
    try {
      connection.close();
    } catch { /*closed*/ }
  }
}
