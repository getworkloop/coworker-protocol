// Interpret only a direct, time-first request. The graph supplies the author,
// destination and original posting time, including on a worker restart.
export function chatTime(
  text: string,
  posted: number,
  files: boolean,
): [] | [string] | [string, number, string, string?] | [
  "cancel",
  null,
  string,
] {
  const input = text.trim();
  const cancel = input.match(
    /^@assistant\s+cancel\s+(?:schedule\s+)?(chat:\d+)\.?$/i,
  );
  if (cancel && !files) return ["cancel", null, cancel[1].toLowerCase()];
  if (/^@assistant\s+cancel\s+(?:schedule\b|chat:)/i.test(input)) {
    return [
      "Nothing cancelled. Try “@assistant cancel schedule chat:12” without attachments.",
    ];
  }
  const every = input.match(/^@assistant\s+every\s+([^,]*)/i);
  if (every && looksLikeInterval(every[1])) {
    const match = input.match(
      /^@assistant\s+every\s+(?:([1-9]\d*)\s+)?(minute|hour)(s?)\s*,\s*(.+)$/is,
    );
    const count = Number(match?.[1] ?? 1);
    const unit = match?.[2].toLowerCase();
    const interval = count * (unit === "hour" ? 3600000 : 60000);
    const due = posted + interval;
    if (
      !match || !posted || files || !!match[3] !== (count !== 1) ||
      !Number.isSafeInteger(due) || due > 8.64e15
    ) {
      return [
        "Nothing scheduled. Send text only, for example “@assistant every 30 minutes, check the build”.",
      ];
    }
    const cadence = count === 1 ? unit : `${count} ${unit}s`;
    const first = new Date(due).toISOString().replace("T", " ").replace(
      /\.\d+Z$/,
      " UTC",
    );
    return [
      `every ${cadence}, first run ${first}`,
      due,
      match[4].trim(),
      // Keep 60000 out of the wire reader's unary integer range.
      String(interval),
    ];
  }
  // Avoid diverting ordinary measurements such as “at 90% CPU”.
  // Unsupported clock expressions should elicit clarification, not run now.
  if (
    !/^@assistant\s+at\s+(?:(?:noon|midnight)\b|\d{1,2}(?::\d|\s*(?:[ap]\.?m|Eastern|UTC|today|tomorrow)\b|\s*,))/i
      .test(input)
  ) return [];
  if (files) return ["Nothing scheduled. Please resend a text-only request."];
  const match = input.match(
    /^@assistant\s+at\s+(\d{1,2})(?::(\d{2}))?\s*(am|pm)\s+(Eastern|UTC)(?:\s+(today|tomorrow))?\s*,\s*(.+)$/is,
  );
  const example =
    "Try “@assistant at 3 pm Eastern tomorrow, check the build and report here.”";
  if (!match || !posted) {
    return [
      "Nothing scheduled. What time, time zone and task should I use? " +
      example,
    ];
  }
  const [, hours, minutes = "00", period, zone, day, instruction] = match;
  if (+hours < 1 || +hours > 12 || +minutes > 59) {
    return ["Nothing scheduled. Please specify a valid time. " + example];
  }
  const eastern = zone.toLowerCase() === "eastern";
  const timeZone = eastern ? "America/New_York" : "UTC";
  const date = Temporal.Instant.fromEpochMilliseconds(posted)
    .toZonedDateTimeISO(timeZone).toPlainDate()
    .add({ days: day?.toLowerCase() === "tomorrow" ? 1 : 0 });
  const hour = +hours % 12 + (period.toLowerCase() === "pm" ? 12 : 0);
  try {
    const due = date.toPlainDateTime({ hour, minute: +minutes })
      .toZonedDateTime(timeZone, { disambiguation: "reject" });
    const label = eastern ? "Eastern (America/New_York)" : "UTC";
    return [
      `${date} at ${+hours}:${minutes} ${period.toUpperCase()} ${label}`,
      due.epochMilliseconds,
      instruction.trim(),
    ];
  } catch (error) {
    if (!(error instanceof RangeError)) throw error;
    return [
      "Nothing scheduled. That time is skipped or repeated by a clock change. Please use UTC.",
    ];
  }
}

// Clarify unsupported durations before the coworker can act on them.
// "Every 3 tests" and "every build failed since Monday" are ordinary chat.
function looksLikeInterval(prefix: string) {
  if (/^[-+.\d]+\s*[smhd]\b/i.test(prefix)) return true;
  const unit = prefix.replace(/^([-+.\d]+\s*|half an?\s+|[a-z-]+\s+)/i, "");
  const duration =
    /^(?:sec(?:ond)?s?|min(?:ute)?s?|hrs?|hours?|days?|weekdays?|weeks?|months?|years?)\b/i;
  const calendar =
    /^(?:mornings?|afternoons?|evenings?|nights?|weekends?|monday|tuesday|wednesday|thursday|friday|saturday|sunday)\b/i;
  return duration.test(prefix) || duration.test(unit) ||
    calendar.test(prefix) || calendar.test(unit);
}
