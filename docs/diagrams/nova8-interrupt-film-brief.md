# NOVA-8 Interrupt Film v2 — Creative Brief

## Subject and accuracy

Subject: how NOVA-8 handles a timer interrupt from `IRQ0` to `RET`.

Verified against:
- `src/computer/index.rs` — instruction boundary, PC push, vector lookup, CPU signal handshake
- `src/interrupts/index.rs` — `IRR`, `IMR`, `ISR`, lowest unmasked pending IRQ
- `src/core/cpu/index.rs` — initial `SP = 0xDFFF`; `PC` initialized to `0x0811`
- `tests/interrupt.rs` — main loop at `0x0823`, handler at `0x0851`, vector entry at `0x0800`

Current wired IRQ sources: timer = `IRQ0`, disk = `IRQ1`; keyboard IRQ is commented out.

## Hooks

1. **"A timer fires. The CPU does not stop."**
2. **"Every interrupt is a controlled detour."**
3. **"The CPU will answer the timer — but only after this instruction."**

## Central message

An interrupt is not a restart. It is a controlled detour: finish the current instruction, save PC, read the vector, run the handler, and `RET` back to exactly where the CPU stopped.

## Style

Dark engineering documentary: deep navy, technical grid, amber IRQ signal, purple hardware, teal handler, Poppins, glass panels, one glowing amber signal packet.

## Storyboard and timing

| Time | Scene | What happens |
| --- | --- | --- |
| 0.0–3.8 s | **A timer fires.** | Full composition: main loop `JMP 0x0823`, timer `IRQ0`, controller with `IRR 1 / IMR 0 / ISR — / CPU int_req 0 / CPU int_ack 0`, CPU partway through the instruction. |
| 3.8–8.4 s | **The controller picks IRQ0.** | Close-up: `IRR 1 → 0`, `ISR — → IRQ0`, `CPU int_req 0 → 1`; CPU finishes `JMP 0x0823`; `CPU int_ack 0 → 1`, `int_req 1 → 0`. |
| 8.4–12.2 s | **Save PC on the stack.** | Close-up: `SP 0xDFFF → 0xDFFE` with `PCH 0x08` at `0xDFFE`, then `SP 0xDFFE → 0xDFFD` with `PCL 0x23` at `0xDFFD`. `ISR = IRQ0 · int_ack 1` while handling is in progress. |
| 12.2–16.2 s | **Vector → handler.** | Close-up: `0x0800 + 2 × 0 = 0x0800`; read `0x51` at `0x0800` and `0x08` at `0x0801`; `PC = 0x0851`. After the vector read, `ISR → —`, `int_ack → 0`. Handler code saves A/B/C and flags only if it needs them. |
| 16.2–19.2 s | **RET returns to 0x0823.** | Close-up: pop `PCL 0x23` (`SP 0xDFFE`), then `PCH 0x08` (`SP 0xDFFF`); `PC = 0x0823`; main loop resumes. |
| 19.2–21.0 s | **End card.** | “NOT A RESTART. A CONTROLLED DETOUR.” |

## State map

- Device IRQ: `IRR bit 0 = 1`; `IMR bit 0 = 0`; `ISR = —`; CPU `int_req = 0`; `int_ack = 0`.
- Controller select: `IRR bit 0 = 0`; `ISR = IRQ0`; CPU `int_req = 1`.
- Instruction finishes: CPU `int_ack = 1`; `int_req = 0`; `ISR` still `0`.
- Vector completed: `ISR → —`; `int_ack → 0`; `PC = 0x0851`.
- Stack: `SP 0xDFFF → 0xDFFE → 0xDFFD`; reverse on `RET`.
- `IMR` is a mask: `0` means IRQ0 is currently open. `ISR` is the in-service field, not the handler routine.

## Motion and review

- One amber packet persists as the interrupt signal through the scenes.
- Close-ups focus on controller, stack, vector/handler, and `RET`; the hook and return show the full composition.
- Values update at the moment the implementation changes them.
- Reviewed at 540×675 (phone-size) and full 1080×1350: titles, key values, and state changes remain readable; subtitles are secondary.
- 4:5, 1080×1350, 30 fps, 21 seconds. No page cuts.
