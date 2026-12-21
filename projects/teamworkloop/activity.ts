// Only fixed public categories and terminal states enter reply history.
// Ignore provider labels, IDs, exit codes, arguments and output.
const categories = new Map([
  ["command", "Command"],
  ["file", "File change"],
  ["tool", "Tool call"],
  ["search", "Web search"],
  ["image", "Image review"],
  ["generation", "Image generation"],
  ["delegation", "Agent task"],
  ["compaction", "Context compaction"],
]);

export function activityNote(activity: unknown, now = new Date()) {
  if (!Array.isArray(activity)) return "";
  const [, kind, , state] = activity;
  const label = categories.get(kind);
  if (!label || !["completed", "failed", "stopped"].includes(state)) return "";
  return now.toISOString().slice(11, 19) + " UTC · " + label + " " + state;
}
