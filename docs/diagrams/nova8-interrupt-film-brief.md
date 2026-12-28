# NOVA-8 Interrupt Film — Production Brief

## Goal

A timer requests an interrupt while the CPU is busy. NOVA-8 finishes the current instruction, saves the resume address, enters the handler, then returns to the same address.

## Reference and identity

Dark engineering-documentary visual identity: deep navy, amber IRQ signal, purple CPU/hardware, blue stack, teal handler, muted inactive components. Original vector components; no copied layouts or artwork from any creator.

## Output

- 4:5, 1080×1350, 30 fps, 18 seconds
- Silent version with all meaning carried by on-screen text
- Editable source (`explain_interrupts_film.py`) and rendered MP4

## Verified technical facts

- Timer = `IRQ0`; disk = `IRQ1`; keyboard IRQ is not currently wired.
- Pending: `IRR = 0x01`, `IMR = 0x00`, `ISR = —`.
- Selected: `IRR = 0x00`, `IMR = 0x00`, `ISR = IRQ0`, `CPU int_req = 1`.
- Current instruction finishes; `CPU int_ack = 1`, `int_req = 0`, `ISR` still `IRQ0`.
- `PC = 0x0823`, `SP = 0xDFFF`.
- Push `PCH = 0x08` at `0xDFFE`; `SP = 0xDFFE`. Push `PCL = 0x23` at `0xDFFD`; `SP = 0xDFFD`.
- `IRQ0` vector at `0x0800`: low `0x51` at `0x0800`, high `0x08` at `0x0801`; `PC = 0x0851`.
- After the handler address is loaded, `ISR = —`, `CPU int_ack = 0`.
- Hardware saves only the PC. Handler code saves A/B/C and flags if it needs them.
- `RET` pops `PCL = 0x23` (`SP = 0xDFFE`), then `PCH = 0x08` (`SP = 0xDFFF`); `PC = 0x0823`; main loop resumes.

## Storyboard

| Time | Beat | Content |
| --- | --- | --- |
| 0.0–2.5 s | Hook | “A timer fires. Does the CPU stop?” Timer `IRQ0`; amber pulse to controller; CPU mid-instruction. |
| 2.5–5.5 s | Finish the instruction | Controller close-up: `IRR = 0x01 / IMR = 0x00 / ISR = —` → `IRR = 0x00 / ISR = IRQ0 / CPU int_req = 1`. CPU completes `JMP 0x0823`; `int_ack = 1`. |
| 5.5–9.0 s | Save the resume address | Stack close-up: `SP 0xDFFF → 0xDFFE` with `PCH 0x08` at `0xDFFE`; `SP 0xDFFE → 0xDFFD` with `PCL 0x23` at `0xDFFD`. |
| 9.0–12.0 s | Read the vector | `IRQ0 → vector at 0x0800`; read `0x51` at `0x0800` and `0x08` at `0x0801`; combine to `PC = 0x0851`; clear `ISR = —`. |
| 12.0–15.0 s | Handler | CPU at `PC = 0x0851`; generic handler work; note: hardware saved PC, handler preserves what it changes if needed. |
| 15.0–17.2 s | Return | `RET` pops `PCL 0x23`, then `PCH 0x08`; `SP = 0xDFFF`; `PC = 0x0823`; main loop resumes. |
| 17.2–18.0 s | End | `finish → save PC → vector → handler → RET`; “Not a restart. A controlled detour.” |

## Motion

- One amber signal thread runs from timer → controller → CPU → stack → vector → handler → return.
- Values update when the implementation changes them; no frozen state labels.
- Close-ups for controller, stack, vector, and handler; full composition at the hook and return.
- No decorative motion, no page-title cards between steps.
- No narration; on-screen text is the complete story.
