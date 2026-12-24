export const sections = [
  "Purpose",
  "Desired outcome",
  "Context",
  "Constraints",
  "Judgment",
  "Measures",
  "Activation",
  "Revalidation",
  "Deactivation",
  "Appendix",
] as const;

export type Bullet = {
  id: number;
  section: typeof sections[number];
  text: string;
};
export type Intent = {
  conversation: number;
  revision: number;
  editor: string;
  bullets: Bullet[];
};
export type Citation = {
  conversation: number;
  revision: number;
  bullet: number;
};

// Zero requests a fresh ID. The host checks retained IDs against current intent.
export function validBullets(
  rows: unknown,
  saved = false,
): rows is [number, Bullet["section"], string][] {
  if (!Array.isArray(rows) || rows.length > 128) return false;
  let size = 0;
  const ids = new Set<number>();
  for (const row of rows) {
    if (!Array.isArray(row) || row.length !== 3) return false;
    const [id, section, text] = row;
    if (
      !Number.isSafeInteger(id) || id < 0 || (saved && !id) || ids.has(id) ||
      !sections.includes(section) || typeof text !== "string" || !text.trim()
    ) return false;
    if (id) ids.add(id);
    size += Array.from(text).length;
  }
  return size <= 16384;
}
