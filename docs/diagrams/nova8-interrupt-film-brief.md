# NOVA-8 Interrupt Film — Creative Brief

## Subject and accuracy

Subject: how NOVA-8 handles a timer interrupt, from IRQ0 assertion to `RET`.

Verified against:
- `src/computer/index.rs` — instruction-boundary acceptance, PC push, vector table lookup
- `src/interrupts/index.rs` — `IRR`, `IMR`, `ISR`; lowest unmasked pending IRQ
- `src/core/cpu/index.rs` — `SP = VRAM - 1 = 0xDFFF`, initial `PC = 0x0811`
- `tests/interrupt.rs` — main PC `0x0823`, handler `0x0851`, vector entry at `0x0800`

Wired IRQ sources in the current implementation: timer = `IRQ0`, disk = `IRQ1`. Keyboard IRQ is commented out.

## Three opening hooks

1. **"A timer fires. The CPU does not stop."** — a device interrupts, but the current instruction is finished first.
2. **"Every interrupt is a controlled detour."** — the CPU leaves the main path and comes back to the same PC.
3. **"The CPU will answer the timer — but only after this instruction."** — immediate attention is not the same as immediate execution.

## Central message

An interrupt is not a restart. It is a controlled detour: finish the instruction, save PC, read the vector, run the handler, and `RET` back to exactly where the CPU stopped.

## Visual style

Dark engineering documentary, not a white slide deck:

- Deep navy background, faint technical grid, soft blue radial light.
- Amber = IRQ / signal / return.
- Purple = hardware, CPU, PC, stack.
- Teal = handler.
- Poppins, large type, glassy dark panels, subtle glow.
- One continuous signal / packet as the visual thread.

## Storyboard and timing

| Time | Scene | What the viewer sees |
| --- | --- | --- |
| 0.0–5.2 s | **A timer fires.** | Main instruction timeline at `0x0823`; timer raises `IRQ0`; controller shows `IRR 1`, `IMR 0`, `ISR 0`; CPU completes the current instruction before accepting. |
| 5.2–11.6 s | **The detour.** | Controller → stack → vector → handler. `0xDFFF → 0xDFFD`; `0xDFFE = PCH 0x08`, `0xDFFD = PCL 0x23`; vector `0x0800/0x0801 = 0x51/0x08`; `PC = 0x0851`. |
| 11.6–16.4 s | **The handoff.** | Hardware saves PC only. Handler must save `A/B/C` + flags. `RET` restores `SP = 0xDFFF`, `PC = 0x0823`; main resumes. |
| 16.4–18.0 s | **End card.** | “NOT A RESTART. A CONTROLLED DETOUR.” |

## Motion design

- Amber IRQ pulse travels timer → controller → CPU.
- CPU instruction progress bar fills, then a check appears.
- A glowing packet travels the detour path: controller → stack → vector → handler.
- Stack rows, vector values, and `PC = 0x0851` update progressively.
- `RET` panel slides in and the main PC is restored.
- Slow scene zoom + cross-zoom/fade transitions; no page-turn cuts.
- No decorative bouncing; every motion represents a real state change.

## Output

- 4:5, 1080×1350, 30 fps, 18 seconds.
- Primary: `nova8-interrupt-film.mp4`.
- Loop: `nova8-interrupt-film.gif`.
- Static: `nova8-interrupt-film-poster.png` / `.svg` / `.pdf`.
