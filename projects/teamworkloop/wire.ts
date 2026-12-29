// A data-only subset of RBel. CR and LF are text parts so a complete
// message always fits on one line. Private numbers use decimal tokens.
function quote(s: string) {
  return '"' + s.replace(/["\\]/g, "\\$&") + '"';
}
export function printData(value: unknown): string {
  return render(value, false);
}

// Private pipes carry lists and records directly. Public clients still use tagged data.
export function printValue(value: unknown): string {
  return render(value, true);
}

function render(value: unknown, internal: boolean): string {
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
    if (internal) {
      if (Number.isInteger(value) && !Number.isSafeInteger(value)) {
        throw Error("Unsafe private integer");
      }
      return String(value);
    }
    return '(number "' + value + '")';
  }
  if (Array.isArray(value)) {
    const items = value.map((item) => render(item, internal));
    if (!internal) items.unshift("array");
    return "(" + items.join(" ") + ")";
  }
  if (typeof value === "object") {
    const fields = Object.entries(value).filter(([, v]) => v !== undefined);
    if (internal) return render(fields, true);
    return "(object" + fields.map(([key, item]) =>
      " (" + printData(key) + " " + printData(item) + ")"
    ).join("") + ")";
  }
  throw Error("Unsupported RBel data");
}

export type Form = string | number | boolean | null | symbol | Form[];
const decimal = /^-?(0|[1-9]\d*)(\.\d+)?([eE][+-]?\d+)?$/;
// Compare the decimal value before and after a trip through Number.
// A different exponent or trailing zeros are fine. Losing digits is not.
function decimalKey(text: string): string {
  const [mantissa, exponent = "0"] = text.split(/[Ee]/);
  const [whole, fraction = ""] = mantissa.replace(/^-/, "").split(".");
  const digits = (whole + fraction).replace(/^0+/, "");
  if (!digits) return "0";
  let end = digits.length;
  while (digits[end - 1] === "0") end--;
  const power = Number(exponent) - fraction.length + digits.length - end;
  const sign = mantissa.startsWith("-") ? "-" : "";
  return sign + digits.slice(0, end) + "e" + power;
}

export function readForm(line: string, internal = false): Form {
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
    if (internal && decimal.test(word)) {
      const value = Number(word);
      if (
        !Number.isFinite(value) ||
        (Number.isInteger(value) && !Number.isSafeInteger(value))
      ) {
        throw Error("Invalid private number");
      }
      const printed = String(value);
      if (word !== printed && decimalKey(word) !== decimalKey(printed)) {
        throw Error("Private number loses decimal precision");
      }
      return value;
    }
    if (
      !internal && /^-?\d+$/.test(word) && Number.isSafeInteger(Number(word))
    ) {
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
  return decode(form, false);
}

function decode(form: Form, internal: boolean): unknown {
  if (typeof form === "symbol") throw Error("Unexpected symbol");
  if (!Array.isArray(form)) return form;
  if (internal && typeof form[0] !== "symbol") {
    return form.map((item) => decode(item, true));
  }
  const fields = form.slice(1);
  switch (head(form)) {
    case "array":
      if (internal) throw Error("Unexpected array tag");
      return fields.map(data);
    case "object": {
      if (internal) throw Error("Unexpected object tag");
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
      if (internal) throw Error("Unexpected number tag");
      if (
        fields.length === 1 && typeof fields[0] === "string" &&
        decimal.test(fields[0]) &&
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

export function readValue<T = unknown>(line: string): T {
  return decode(readForm(line, true), true) as T;
}

// A name is data. Only the receiving dispatcher decides what to do with it.
export function readCall<
  T extends [string, ...unknown[]] = [string, ...unknown[]],
>(line: string): T {
  const form = readForm(line, true);
  const operation = head(form);
  if (
    !Array.isArray(form) || !/^[a-zA-Z][a-zA-Z0-9-]*$/.test(operation) ||
    operation === "array"
  ) {
    throw Error("Invalid operation");
  }
  return [operation, ...form.slice(1).map((value) => decode(value, true))] as T;
}

export function storeCommand([op, ...args]: unknown[]): string {
  if (
    typeof op !== "string" || !/^[a-z][a-z0-9-]*$/.test(op) || op === "array"
  ) {
    throw Error("Invalid store operation");
  }
  if (
    [
      "history",
      "history-page",
      "history-pages",
      "history-turn",
      "read-position",
      "read-through",
      "stop",
    ]
      .includes(op)
  ) {
    const [fields] = args;
    if (
      args.length !== 1 || !fields || typeof fields !== "object" ||
      Array.isArray(fields)
    ) {
      throw Error("Expected named store fields");
    }
    let line = "(" + op;
    for (const [key, value] of Object.entries(fields)) {
      if (!/^[a-z][a-z0-9-]*$/.test(key)) throw Error("Invalid field name");
      line += ` (${key} ${printValue(value)})`;
    }
    return line + ")";
  }
  return "(" + [op, ...args.map(printValue)].join(" ") + ")";
}
