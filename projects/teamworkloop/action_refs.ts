import type { UuidRefs } from "./uuid_refs.ts";

type Input = Record<string, unknown>;
type Pairs = [string, unknown][];
type Request = [string | null, Input | null];

// Match the private action contracts in cwr.rbel.md. Only translate identity
// slots. In particular, Markdown, timestamps and edit revisions are opaque.
const details =
  /--(set--conversation_summary|read--conversation_intent|(?:add|edit|move|remove)--intent_bullet)$/;
const inputs = new Map([
  ["conversation", "conversation_ref"],
  ["bullet", "bullet_ref"],
  ["before", "before_ref"],
  ["id", "schedule_ref"],
]);

export function actionInput(
  refs: UuidRefs,
  caller: string,
  [address, input]: Request,
): Request | undefined {
  if (address === null || !input) return [address, input];
  if (address.startsWith("cwp://") || address.startsWith("~")) {
    const name = refs.lookup("actions", address);
    if (typeof name !== "string") return;
    address = name;
  }
  if (address.startsWith("@scheduler--")) {
    if ("id" in input) return;
    if (!("schedule_ref" in input)) return [address, input];
    const { schedule_ref, ...rest } = input;
    if (typeof schedule_ref !== "string") return;
    const key = refs.lookup("schedules", schedule_ref);
    const prefix = JSON.stringify(caller) + "/";
    if (typeof key === "string" && key.startsWith(prefix)) {
      return [address, { ...rest, id: key.slice(prefix.length) }];
    }
    return;
  }
  if (!details.test(address) && address !== "@notifications--register--watch") {
    return [address, input];
  }
  const { conversation_ref, bullet_ref, before_ref, ...fields } = input;
  if (
    typeof conversation_ref !== "string" ||
    ["conversation", "bullet", "before"].some((k) => Object.hasOwn(fields, k))
  ) return;
  const conversation = refs.lookup("conversations", conversation_ref);
  if (typeof conversation !== "number") return;
  fields.conversation = conversation;
  for (
    const [key, value] of [["bullet", bullet_ref], [
      "before",
      before_ref,
    ]] as const
  ) {
    if (value === undefined) continue;
    if (key === "before" && value === "end") {
      fields.before = 0;
      continue;
    }
    if (typeof value !== "string") return;
    const binding = refs.lookup("bullets", value);
    if (
      typeof binding !== "string" || !binding.startsWith(conversation + "/")
    ) return;
    fields[key] = Number(binding.split("/")[1]);
  }
  return [address, fields];
}

function offer(refs: UuidRefs, row: Pairs) {
  const fields = Object.fromEntries(row);
  const address = fields.address as string;
  const renamed = (fields.input as Pairs).map(([key, spec]) => {
    const ref = inputs.get(key);
    if (!ref) return [key, spec];
    return [
      ref,
      (spec as Pairs).map(([k, v]) => [k, k === "type" ? "string" : v]),
    ];
  });
  const output = (fields.output as Pairs).map(([key, type]) => {
    if (key === "bullet" || key === "id") return [inputs.get(key), "string"];
    return [key, key.endsWith("_ref") ? "string" : type];
  });
  const description = (fields.description as string)
    .replace("[id, section,", "[bullet_ref, section,")
    .replace("before 0", 'before_ref "end"')
    .replace("[request_id,conversation,", "[request_id,conversation_ref,")
    .replace("[conversation,id,", "[conversation_ref,schedule_ref,")
    .replace("conversation alone", "conversation_ref alone").replaceAll(
      "ID",
      "ref",
    );
  const { message, version, ...rest } = fields;
  return Object.entries({
    ...rest,
    action_ref: refs.ref("actions", address),
    description,
    input: renamed,
    output,
    ...(message !== undefined
      ? {
        message_ref: refs.ref("messages", message as number),
        version_ref: refs.ref("versions", version as number),
      }
      : {}),
  });
}

export function actionOutput(
  refs: UuidRefs,
  caller: string,
  [address, input]: Request,
  reply: unknown[],
) {
  const [status, body] = reply;
  if (status !== 200) return reply;
  if (address === null) {
    return [
      status,
      (body as Pairs[]).map((row) => offer(refs, row)),
    ];
  }
  const schedule = (id: string) =>
    refs.ref("schedules", JSON.stringify(caller) + "/" + id);
  const bullet = (id: number) =>
    refs.ref("bullets", input!.conversation + "/" + id);
  return [
    status,
    (body as Pairs).map(([key, value]) => {
      switch (key) {
        case "bullet":
          return ["bullet_ref", bullet(value as number)];
        case "bullets":
          return [
            key,
            (value as [number, ...unknown[]][]).map((
              [id, ...row],
            ) => [bullet(id), ...row]),
          ];
        case "id":
          return ["schedule_ref", schedule(value as string)];
        case "watches":
          return [
            key,
            (value as [string, number, string][]).map((
              [id, room, instruction],
            ) => [id, refs.ref("conversations", room), instruction]),
          ];
        case "schedules":
          return [
            key,
            (value as [number, string, ...unknown[]][]).map((
              [room, id, ...row],
            ) => [
              refs.ref("conversations", room),
              schedule(id),
              ...row,
            ]),
          ];
        case "grade_ref":
          return [key, refs.ref("grades", JSON.stringify(value))];
        case "version_ref":
          return [key, refs.ref("versions", value as number)];
        case "checkpoint_ref":
          return [key, refs.ref("checkpoints", value as number)];
        default:
          return [key, value];
      }
    }),
  ];
}
