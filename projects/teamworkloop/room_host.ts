// A room invite selects the room. Only a bare Mesh root can select its host.
export function roomHost(address: string): string {
  if (!/^cwp:/i.test(address)) return address;
  const match =
    /^cwp:\/\/com\.teamworkloop\.mesh\.(customer\.)?([a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?)\/?$/
      .exec(address);
  if (!match) {
    throw Error(
      "Expected a Mesh room root such as cwp://com.teamworkloop.mesh.studio/",
    );
  }
  return match[2] + "." + (match[1] ?? "") + "mesh.teamworkloop.com";
}

export async function dialRoom<T>(
  address: string,
  dial: (host: string) => Promise<T>,
): Promise<T> {
  const host = roomHost(address);
  if (host === address) return dial(host);
  try {
    return await dial(host);
  } catch (cause) {
    const detail = cause instanceof Error ? cause.message : String(cause);
    throw Error(
      `Could not connect to ${host}. ${detail}\nCheck Mesh DNS, the room port and the invitation.`,
      { cause },
    );
  }
}
