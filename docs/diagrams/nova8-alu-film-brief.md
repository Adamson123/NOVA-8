# NOVA-8 ALU Film — Signed and Unsigned Math

## Central idea

The same byte can mean two different numbers. NOVA-8 uses separate opcodes for the unsigned and signed interpretations, and the ALU writes all four flags after every operation.

## Verified example

Start from the same snapshot:

- `A = 0x9C` → unsigned `156`; signed `i8` `-100`
- `B = 0x07`

### Multiply

- `MUL` treats A/B as unsigned: `156 × 7 = 1092 = 0x0444` → `B = 0x04`, `A = 0x44`.
- Flags: `Z=0 S=0 C=1 V=0`. `C` means the high byte B is nonzero; `V` is always 0 for MUL.
- `IMUL` treats A/B as signed: `-100 × 7 = -700 = 0xFD44` → `B = 0xFD`, `A = 0x44`.
- Flags: `Z=0 S=0 C=0 V=1`. `V` means the product does not fit in `i8`; `C` is always 0 for IMUL.

### Divide

- `DIV`: `156 ÷ 7 = 22 remainder 2` → `A = 0x16`, `B = 0x02`; flags `Z=0 S=0 C=0 V=0`.
- `IDIV`: `-100 ÷ 7 = -14 remainder -2` → `A = 0xF2`, `B = 0xFE`; flags `Z=0 S=1 C=0 V=0`.
- Both `DIV` and `IDIV` truncate toward zero; for `IDIV`, the remainder keeps the sign of A.
- Division stores the quotient in A and the remainder in B.

### Edge case

`DIV`/`IDIV` by zero leaves A and B unchanged, sets `V=1` and `C=0`; Z and S describe the unchanged A.

## Storyboard

| Time | Beat |
| --- | --- |
| 0.0–3.0 s | Hook: `0x9C` as both `156` and `-100`; “Same bits. Different number.” |
| 3.0–5.0 s | One fresh A/B snapshot branches into an unsigned path and a signed path. |
| 5.0–10.0 s | `MUL`/`IMUL`: expression → B:A result → flags. Shared low byte `A = 0x44`; high byte and overflow differ. |
| 10.0–16.0 s | Fresh snapshot; `DIV`/`IDIV`: expression → A quotient/B remainder → flags. |
| 16.0–20.0 s | Z, S, C, V meanings with examples from the two operations; every ALU op writes all four flags. |
| 20.0–24.0 s | Divide-by-zero edge case; end headline “Signed and unsigned math, handled by the ALU.” |

## Visual direction

- Dark NOVA-8 identity: deep navy, amber A/result, blue unsigned path, teal signed path, red error/overflow accents.
- A and B remain visually consistent throughout; the top input snapshot persists across the multiply and divide scenes.
- The ALU result is the same for the shared low byte `0x44`; the high byte and C/V distinction are called out.
- Motion carries the data: packets move from the snapshot, through expression/result registers, and the flags appear after each result.
- Silent version; on-screen text carries the complete explanation.

## PDF companion

`build_alu_pdf.py` builds a 7-page static storyboard from the film frames: hook, snapshot, multiply, divide, flags, edge case, and end card.

`explain_alu_cheatsheet.py` builds the public 2-page reference PDF: page 1 is the signed/unsigned example comparison; page 2 is the complete flag contract plus edge cases.

## Review checklist

- 4:5, 1080×1350, 30 fps, 24 seconds.
- Checked at phone size (540×675): titles, register values, flags, and final headline remain readable.
- Verify values against `docs/alu-flags.md` and the ALU flag tests.
