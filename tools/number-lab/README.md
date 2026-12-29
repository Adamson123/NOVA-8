# Number Lab

A standalone number-base converter. No build step and no network requests.

Open `index.html` in a browser.

## What it does

- Paste decimal, `0x` hex, `0b` binary, `0o` octal, or `0d` decimal.
- Choose the source base if the value is ambiguous.
- Switch the output view with the target buttons: Decimal, Hex, Binary, Octal, Base 36, Signed, Char, or All.
- Copy any result.
- Add as many boxes as you need.
- Use **Side by side** or **Vertical** layout.
- Box contents and layout are saved in `localStorage`.
- Uses `BigInt`, so large values do not lose precision.

`Signed` shows 8-, 16-, 32-, and 64-bit two's-complement interpretations, with both unsigned and signed values.

`Char` interprets the value as a Unicode code point. Control characters show
as `control` instead of an invisible glyph.

## Tests

```bash
node converter.test.js
```
