# NOVA-8 ALU flag contract

Every ALU operation writes all four flags. No ALU operation leaves a flag
stale from an earlier instruction.

`Z` and `S` describe the canonical 8-bit result: the value written to `A`, except
for `CMP` (the temporary `A - B` difference). `MUL`/`IMUL` use the low byte
`A`; `DIV`/`IDIV` use the quotient in `A`. `C`/`V` are operation-specific.

| Operation | Z / S | C | V |
| --- | --- | --- | --- |
| `ADD` | result | carry | signed overflow |
| `SUB` | result | borrow | signed overflow |
| `INC` | result | unsigned wrap | `A` was `0x7F` before increment |
| `DEC` | result | unsigned borrow | `A` was `0x80` before decrement |
| `AND`, `OR`, `XOR`, `NOT` | result | 0 | 0 |
| `MUL` | low byte `A` | high byte `B != 0` | 0 |
| `IMUL` | low byte `A` | 0 | product does not fit in `i8` |
| `DIV` | quotient `A` | 0 | 0 |
| `IDIV` | quotient `A` | 0 | signed division overflow |
| `CMP` | temporary `A - B` | borrow (`A < B` unsigned) | signed overflow |

## Edge cases

- `MUL` stores the 16-bit product in `B:A`. `C` records that the product
  needed more than one byte.
- `IMUL` stores the signed 16-bit product in `B:A`. `V` records that the
  product no longer fits in a signed byte; `C` is always 0.
- `DIV`/`IDIV` store the quotient in `A` and remainder in `B`.
- Divide by zero leaves `A`/`B` unchanged, sets `V`, and clears `C`.
  `Z` and `S` describe the unchanged `A`.
- `IDIV` also sets `V` for `i8::MIN / -1`, including its remainder handling.
- `CMP` never writes `A`; it only updates flags.
- `Z` tests whether the 8-bit result is zero; `S` is bit 7 of the canonical result.

## Implementation

All operations call `Computer::update_flags(result: u8, carry: bool, overflow: bool)`
in `src/computer/micro_ops/alu_operations.rs`, which always writes `zero`,
`sign`, `carry`, and `overflow`.

Flag coverage is pinned by tests in:

- `tests/arithmetic.rs` — `ADD`, `SUB`, `INC`, `DEC`, `MUL`, `IMUL`, `DIV`, `IDIV`
- `tests/bitwise.rs` — `AND`, `OR`, `XOR`, `NOT`
- `tests/branch.rs` — `CMP`

The tests use `tests/common/mod.rs::assert_flags` to check all four flags.
