// A data-only subset of RBel. CR and LF are text parts so a complete
// message always fits on one line. Decimal text preserves large IDs.
function quote(s: string) {
  return '"' + s.replace(/["\\]/g, "\\$&") + '"';
}
export function printData(value: unknown): string {
  if (value == null) return "null";
  if (typeof value === "boolean") return value ? "t" : "false";
  if (typeof value === "string") {
    if (!/[\r\n]/.test(value)) return quote(value);
    const parts = value.split(/([\r\n])/).map((s, i) =>
      i % 2 === 0 ? quote(s) : s === "\n" ? "lf" : "cr"
    );
    return "(text " + parts.join(" ") + ")";
  }
  if (typeof value === "number" && Number.isFinite(value)) {
    return '(number "' + value + '")';
  }
  if (Array.isArray(value)) {
    return "(array" + value.map((x) => " " + printData(x)).join("") + ")";
  }
  if (typeof value === "object") {
    return "(object" + Object.entries(value).filter(([, v]) => v !== undefined)
      .map(([k, v]) => " (" + printData(k) + " " + printData(v) + ")").join(
        "",
      ) +
      ")";
  }
  throw Error("Unsupported RBel data");
}

export type Form = string | number | boolean | null | symbol | Form[];
export function readForm(line: string): Form {
  const token = /\s*(\(|\)|"(?:[^"\\\r\n]|\\["\\])*"|[^\s()"]+)/gy;
  let at = 0;
  function item(depth: number): Form | undefined {
    if (depth > 128) throw Error("Nested RBel data too deep");
    token.lastIndex = at;
    const match = token.exec(line);
    if (!match) throw Error("Incomplete RBel data");
    at = token.lastIndex;
    const word = match[1];
    if (word === ")") return;
    if (word === "(") {
      const fields: Form[] = [];
      let x;
      while ((x = item(depth + 1)) !== undefined) fields.push(x);
      return fields;
    }
    if (word.startsWith('"')) {
      return word.slice(1, -1).replace(/\\(["\\])/g, "$1");
    }
    if (word === "t") return true;
    if (word === "false") return false;
    if (word === "null") return null;
    if (/^-?\d+$/.test(word) && Number.isSafeInteger(Number(word))) {
      return Number(word);
    }
    return Symbol(word);
  }
  const form = item(0);
  if (form === undefined || line.slice(at).trim()) {
    throw Error("Expected one RBel form");
  }
  return form;
}

export function head(form: Form): string {
  if (!Array.isArray(form) || typeof form[0] !== "symbol") {
    throw Error("Expected a named form");
  }
  return form[0].description!;
}
export function data(form: Form): unknown {
  if (typeof form === "symbol") throw Error("Unexpected symbol");
  if (!Array.isArray(form)) return form;
  const fields = form.slice(1);
  switch (head(form)) {
    case "array":
      return fields.map(data);
    case "object": {
      const entries = fields.map((pair) => {
        if (!Array.isArray(pair) || pair.length !== 2) {
          throw Error("Expected a pair");
        }
        const key = data(pair[0]);
        if (typeof key !== "string") throw Error("Invalid field name");
        return [key, data(pair[1])];
      });
      const result = Object.fromEntries(entries);
      if (Object.keys(result).length !== entries.length) {
        throw Error("Repeated key");
      }
      return result;
    }
    case "number":
      if (
        fields.length === 1 && typeof fields[0] === "string" &&
        /^-?(0|[1-9]\d*)(\.\d+)?([eE][+-]?\d+)?$/.test(fields[0]) &&
        Number.isFinite(Number(fields[0]))
      ) return Number(fields[0]);
      break;
    case "text":
      if (fields.length % 2 === 0) break;
      return fields.map((part, i) => {
        if (!(i % 2) && typeof part === "string") return part;
        if (
          i % 2 && typeof part === "symbol" &&
          ["lf", "cr"].includes(part.description!)
        ) return part.description === "lf" ? "\n" : "\r";
        throw Error("Invalid text part");
      }).join("");
  }
  throw Error("Invalid RBel data");
}
export function readData<T = unknown>(line: string): T {
  return data(readForm(line)) as T;
}
