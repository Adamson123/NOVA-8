const assert = require("node:assert/strict");
const {
  parseNumber,
  formatValue,
  formatAll,
  signedTable,
  bitInfo,
} = require("./converter.js");

assert.deepEqual(parseNumber("255", "auto"), { value: 255n, base: 10 });
assert.deepEqual(parseNumber("0xFF", "auto"), { value: 255n, base: 16 });
assert.deepEqual(parseNumber("0b1010", "auto"), { value: 10n, base: 2 });
assert.deepEqual(parseNumber("0o17", "auto"), { value: 15n, base: 8 });
assert.deepEqual(parseNumber("FF", "auto"), { value: 255n, base: 16 });
assert.deepEqual(parseNumber("Z", "auto"), { value: 35n, base: 36 });
assert.deepEqual(parseNumber("-0x10", "auto"), { value: -16n, base: 16 });
assert.deepEqual(parseNumber("1_000", "auto"), { value: 1000n, base: 10 });
assert.deepEqual(parseNumber("0d42", "auto"), { value: 42n, base: 10 });
assert.deepEqual(parseNumber("1010", "2"), { value: 10n, base: 2 });
assert.deepEqual(parseNumber("0x10", "16"), { value: 16n, base: 16 });
assert.throws(() => parseNumber("2", "2"), /not a digit/);
assert.throws(() => parseNumber("", "auto"), /Paste a number/);

assert.equal(formatValue(255n, "hex").value, "0xFF");
assert.equal(formatValue(255n, "bin").value, "0b1111 1111");
assert.equal(formatValue(255n, "oct").value, "0o377");
assert.equal(formatValue(255n, "b36").value, "73");
assert.equal(formatValue(65n, "char").value, "A");
assert.equal(formatValue(-255n, "hex").value, "-0xFF");
assert.equal(formatValue(0x1f600n, "char").value, "😀");
assert.equal(formatValue(0x110000n, "char").copy, "");
assert.equal(formatValue(10n, "char").value, "control");
assert.equal(formatAll(255n).length, 6);
assert.deepEqual(bitInfo(255n), { bits: 8, bytes: 1 });
assert.deepEqual(bitInfo(0n), { bits: 1, bytes: 1 });
assert.deepEqual(signedTable(0x9cn)[0], { width: 8, unsigned: "156", signed: "-100" });
assert.deepEqual(signedTable(0xffn)[0], { width: 8, unsigned: "255", signed: "-1" });
assert.deepEqual(signedTable(0x7fn)[0], { width: 8, unsigned: "127", signed: "127" });
assert.deepEqual(signedTable(-1n)[0], { width: 8, unsigned: "255", signed: "-1" });
assert.deepEqual(signedTable(300n)[0], { width: 8, unsigned: "44", signed: "44" });

console.log("converter tests passed");
