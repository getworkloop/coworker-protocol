// Host capability for Hello Assistant. Empty text signals an invalid zone.
export function clock(zone: unknown, now = new Date()): string {
  if (typeof zone !== "string" || !zone) return "";
  try {
    return new Intl.DateTimeFormat("en-GB", {
      timeZone: zone,
      dateStyle: "medium",
      timeStyle: "long",
      hourCycle: "h23",
    }).format(now);
  } catch (error) {
    if (error instanceof RangeError) return "";
    throw error;
  }
}
