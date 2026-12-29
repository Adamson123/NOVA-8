(function (root, factory) {
  const api = factory();
  if (typeof module === "object" && module.exports) module.exports = api;
  root.NumberLab = api;
})(typeof globalThis !== "undefined" ? globalThis : this, function () {
  const DIGITS = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ";
  const SPECS = {
    dec: { label: "Decimal", base: 10, prefix: "", group: 0 },
    hex: { label: "Hex", base: 16, prefix: "0x", group: 0 },
    bin: { label: "Binary", base: 2, prefix: "0b", group: 4 },
    oct: { label: "Octal", base: 8, prefix: "0o", group: 0 },
    b36: { label: "Base 36", base: 36, prefix: "", group: 0 },
    char: { label: "Character", base: null, prefix: "", group: 0 },
  };
  const ORDER = ["dec", "hex", "bin", "oct", "b36", "char"];

  function normalize(raw) {
    return String(raw == null ? "" : raw).trim().replace(/[\s_,]/g, "");
  }

  function splitSign(clean) {
    let sign = 1;
    if (clean[0] === "-") {
      sign = -1;
      clean = clean.slice(1);
    } else if (clean[0] === "+") {
      clean = clean.slice(1);
    }
    return { sign, body: clean };
  }

  function prefixFor(base) {
    if (base === 2) return "0b";
    if (base === 8) return "0o";
    if (base === 10) return "0d";
    if (base === 16) return "0x";
    if (base === 36) return "0z";
    return "";
  }

  function detectBase(body) {
    const lower = body.toLowerCase();
    if (lower.startsWith("0x")) return { base: 16, digits: body.slice(2) };
    if (lower.startsWith("0b")) return { base: 2, digits: body.slice(2) };
    if (lower.startsWith("0o")) return { base: 8, digits: body.slice(2) };
    if (lower.startsWith("0d")) return { base: 10, digits: body.slice(2) };
    if (lower.startsWith("0z")) return { base: 36, digits: body.slice(2) };
    if (/[a-z]/i.test(body)) {
      return /^[0-9a-f]+$/i.test(body)
        ? { base: 16, digits: body }
        : { base: 36, digits: body };
    }
    return { base: 10, digits: body };
  }

  function parseNumber(raw, source) {
    const clean = normalize(raw);
    if (!clean) throw new Error("Paste a number first.");

    const { sign, body } = splitSign(clean);
    if (!body) throw new Error("Paste a number after the sign.");

    let base;
    let digits;
    if (source == null || source === "auto") {
      ({ base, digits } = detectBase(body));
    } else {
      base = Number(source);
      if (!Number.isInteger(base) || base < 2 || base > 36) {
        throw new Error("Base must be between 2 and 36.");
      }
      digits = body;
      const prefix = prefixFor(base);
      if (prefix && digits.toLowerCase().startsWith(prefix)) {
        digits = digits.slice(prefix.length);
      }
    }

    if (!digits) throw new Error("No digits after the prefix.");

    let value = 0n;
    for (const char of digits.toUpperCase()) {
      const digit = DIGITS.indexOf(char);
      if (digit < 0 || digit >= base) {
        throw new Error(`"${char}" is not a digit in base ${base}.`);
      }
      value = value * BigInt(base) + BigInt(digit);
    }

    return { value: sign < 0 ? -value : value, base };
  }

  function formatBase(value, base, prefix, group) {
    const negative = value < 0n;
    const absolute = negative ? -value : value;
    let digits = absolute.toString(base).toUpperCase();
    if (group > 0) {
      const parts = [];
      for (let end = digits.length; end > 0; end -= group) {
        parts.unshift(digits.slice(Math.max(0, end - group), end));
      }
      digits = parts.join(" ");
    }
    return `${negative ? "-" : ""}${prefix}${digits}`;
  }

  function formatValue(value, key) {
    if (key === "char") {
      if (value < 0n || value > 0x10ffffn) {
        return { key, label: "Character", value: "—", copy: "", meta: "Not a Unicode code point" };
      }
      const code = Number(value);
      const isControl = code < 0x20 || (code >= 0x7f && code <= 0x9f);
      const hex = code.toString(16).toUpperCase().padStart(4, "0");
      if (isControl) {
        return { key, label: "Character", value: "control", copy: "", meta: `U+${hex}` };
      }
      const char = String.fromCodePoint(code);
      const shown = char === " " ? "␠" : char;
      return { key, label: "Character", value: shown, copy: char, meta: `U+${hex}` };
    }

    const spec = SPECS[key];
    if (!spec) throw new Error(`Unknown format: ${key}`);
    const text = formatBase(value, spec.base, spec.prefix, spec.group);
    return { key, label: spec.label, value: text, copy: text, meta: "" };
  }

  function formatAll(value) {
    return ORDER.map((key) => formatValue(value, key));
  }

  function signedTable(value) {
    return [8, 16, 32, 64].map((width) => ({
      width,
      unsigned: BigInt.asUintN(width, value).toString(),
      signed: BigInt.asIntN(width, value).toString(),
    }));
  }

  function bitInfo(value) {
    const absolute = value < 0n ? -value : value;
    const bits = absolute === 0n ? 1 : absolute.toString(2).length;
    const bytes = Math.ceil(bits / 8);
    return { bits, bytes };
  }

  return { parseNumber, formatValue, formatAll, signedTable, bitInfo, ORDER, SPECS };
});
