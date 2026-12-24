// Format a supplied instant without consulting the clock.
export function formatTime(request: unknown): string {
  if (!Array.isArray(request) || request.length !== 2) return "";
  const [ms, zone] = request;
  if (typeof ms !== "string" || !/^-?[0-9]+$/.test(ms)) return "";
  if (typeof zone !== "string" || !zone) return "";
  try {
    return new Intl.DateTimeFormat("en-GB", {
      timeZone: zone,
      dateStyle: "medium",
      timeStyle: "long",
      hourCycle: "h23",
    }).format(Number(ms));
  } catch (error) {
    if (error instanceof RangeError) return "";
    throw error;
  }
}
