#!/usr/bin/env python3
"""Build the two-page NOVA-8 interrupt PDF: infographic + exact explanation."""
from __future__ import annotations

import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))

from explain_interrupts_infographic import (
    FONT,
    H,
    INK,
    MINT,
    MUTED,
    PURPLE,
    PURPLE_DARK,
    ROW_GAP,
    ROW_H,
    TEAL,
    TEAL_DARK,
    W,
    card,
    circle_num,
    color_icon,
    line,
    render,
    text,
)

OUT = Path("/tmp/nova8-interrupt-infographic")

STEPS = [
    ("IRQ", [
        "Timer IRQ0 raises its line; the controller sets IRR bit 0 = 1.",
        "IMR bit 0 = 0, so IRQ0 is not masked. ISR is still 0.",
    ]),
    ("Pick", [
        "The controller scans bit 0 upward and takes the lowest unmasked pending IRQ.",
        "It sets ISR = 0 and int_req = 1.",
    ]),
    ("Finish", [
        "The CPU does not jump mid-instruction. It finishes the current instruction;",
        "int_ack is set after the instruction's final micro-op.",
    ]),
    ("Save PC", [
        "PC = 0x0823, SP = 0xDFFF. Push PCH 0x08 at 0xDFFE; SP = 0xDFFE.",
        "Push PCL 0x23 at 0xDFFD; SP = 0xDFFD.",
    ]),
    ("Vector", [
        "Vector address = 0x0800 + 2 × 0 = 0x0800.",
        "Read low 0x51, high 0x08; load PC = 0x0851.",
    ]),
    ("Run", [
        "CPU fetches the first handler instruction at 0x0851. Hardware saved only PC.",
        "Handler saves A/B/C and flags if it needs them, then runs its code.",
    ]),
    ("RET", [
        "RET pops PCL 0x23 from 0xDFFD; SP = 0xDFFE.",
        "Pops PCH 0x08 from 0xDFFE; SP = 0xDFFF; PC = 0x0823; main resumes.",
    ]),
]


def page2():
    out = [
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}" viewBox="0 0 {W} {H}">',
        f'<rect width="{W}" height="{H}" fill="#FFFFFF"/>',
        # brand
        '<rect x="30" y="30" width="10" height="70" rx="5" fill="#0F9D8A"/>',
        text(52, 58, "NOVA-8", 22, INK, 700, "start"),
        text(52, 84, "interrupt explained", 14, MUTED, 500, "start"),
        text(30, 145, "What is happening, exactly", 46, INK, 700, "start"),
        text(30, 184,
             "One timer interrupt: main PC 0x0823 → handler 0x0851 → RET → main again.",
             19, MUTED, 500, "start"),
    ]

    y = 220
    for i, (label, lines) in enumerate(STEPS):
        fill = "#FAF5FF" if i % 2 == 0 else "#F0FDFA"
        stroke = PURPLE if i % 2 == 0 else TEAL
        out.append(card(160, y, 1100, 145, fill, stroke))
        out.append(circle_num(84, y + 60, i + 1))
        out.append(text(84, y + 132, label, 18, INK, 600))
        for j, s in enumerate(lines):
            out.append(text(190, y + 50 + j * 34, s, 20, INK, 500, "start"))
        y += 157

    out.append(card(160, 1340, 1100, 120, "#FFFBEB", "#F59E0B"))
    out.append(text(184, 1382,
                    "Hardware saves only the PC. The handler saves A/B/C and flags if it needs them.",
                    21, "#78350F", 600, "start"))
    out.append(text(184, 1422,
                    "One IRQ is in service at a time. The controller picks the lowest unmasked pending bit.",
                    19, "#78350F", 500, "start"))
    out.append(line(30, 1500, 1294, 1500, "#E2E8F0", 2))
    out.append(text(30, 1537, "Example: timer IRQ0. Disk IRQ1 is also wired; keyboard IRQ is commented out.", 15, MUTED, 500, "start"))
    out.append(text(1294, 1537, "NOVA-8 · 8-bit CPU · 16-bit address space", 15, MUTED, 500, "end"))
    out.append("</svg>")
    return "\n".join(out)


def main():
    (OUT / "page1.svg").write_text(render(None))
    (OUT / "page2.svg").write_text(page2())
    for n in (1, 2):
        subprocess.run(["rsvg-convert", "-f", "pdf", "-o", str(OUT / f"page{n}.pdf"),
                        str(OUT / f"page{n}.svg")], check=True)
    out_pdf = Path(__file__).parent / "nova8-interrupt-infographic.pdf"
    subprocess.run(["pdfunite", str(OUT / "page1.pdf"), str(OUT / "page2.pdf"), str(out_pdf)], check=True)
    subprocess.run(["rsvg-convert", "-w", str(W), str(OUT / "page2.svg"), "-o",
                    str(Path(__file__).parent / "nova8-interrupt-explained-page.png")], check=True)
    print("built 2-page PDF and explanation page")


if __name__ == "__main__":
    main()
