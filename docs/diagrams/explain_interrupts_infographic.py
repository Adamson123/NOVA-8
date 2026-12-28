#!/usr/bin/env python3
"""ByteByteGo-style NOVA-8 interrupt infographic (static + subtle loop)."""
from __future__ import annotations

import math
import subprocess
from pathlib import Path

W, H = 1324, 1600
FPS = 20
ROW_TOP = 160
ROW_H = 170
ROW_GAP = 20
ROWS = 7
DURATION = 14.0
FRAMES = int(FPS * DURATION)

OUT = Path("/tmp/nova8-interrupt-infographic")
SVG_DIR = OUT / "svg"
PNG_DIR = OUT / "png"
SVG_DIR.mkdir(parents=True, exist_ok=True)
PNG_DIR.mkdir(parents=True, exist_ok=True)

FONT = "Poppins, DejaVu Sans, sans-serif"
PURPLE = "#7C3AED"
PURPLE_DARK = "#5B21B6"
LAVENDER = "#FAF5FF"
TEAL = "#0F9D8A"
TEAL_DARK = "#0F766E"
MINT = "#F0FDFA"
INK = "#111827"
MUTED = "#64748B"
GOLD = "#F59E0B"
RED = "#EF4444"
GREEN = "#22C55E"
BLUE = "#2563EB"
COLOR_ICON_DIR = Path(__file__).parent / "icons" / "color"

ROWS_DATA = [
    ("IRQ", "DEVICE", "Timer raises IRQ0 → IRR bit 0 = 1.",
     "HANDLER", "Handler dormant: no handler instruction has run."),
    ("Pick", "CONTROLLER", "IRR bit 0 clears; ISR = IRQ0; CPU int_req = 1.",
     "HANDLER", "Still dormant: CPU must finish the current instruction."),
    ("Finish", "CPU", "Current instruction completes; int_ack at the boundary.",
     "HANDLER", "No jump yet: handler entry is not loaded."),
    ("Save", "STACK", "Push PCH 08 → 0xDFFE, PCL 23 → 0xDFFD; SP = 0xDFFD.",
     "HANDLER", "Not running: handler entry address is still pending."),
    ("Vector", "VECTOR TABLE", "Read 0x0800 = 51, 0x0801 = 08 → PC = 0x0851.",
     "HANDLER", "CPU is now at handler entry 0x0851."),
    ("Run", "CPU", "Fetch handler instruction at 0x0851. Hardware saved PC only.",
     "HANDLER", "Save A/B/C + flags if it needs them, then run handler code."),
    ("RET", "STACK", "RET pops PCL 23, then PCH 08; SP = 0xDFFF.",
     "HANDLER", "Restore saved state; PC = 0x0823; main resumes."),
]


def esc(s):
    return s.replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;")


def text(x, y, s, size=16, color=INK, weight=400, anchor="middle", **attrs):
    a = " ".join(f'{k.replace("_", "-")}="{v}"' for k, v in attrs.items())
    return (
        f'<text x="{x}" y="{y}" text-anchor="{anchor}" font-family="{FONT}" '
        f'font-size="{size}" font-weight="{weight}" fill="{color}" {a}>{esc(s)}</text>'
    )


def rect(x, y, w, h, fill, stroke, rx=16, sw=3, opacity=1.0):
    return (
        f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="{rx}" fill="{fill}" '
        f'stroke="{stroke}" stroke-width="{sw}" opacity="{opacity}"/>'
    )


def line(x1, y1, x2, y2, color=MUTED, sw=3, dash=None):
    d = f' stroke-dasharray="{dash}"' if dash else ""
    return f'<line x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}" stroke="{color}" stroke-width="{sw}"{d}/>'


def arrow(x1, y1, x2, y2, color=MUTED, sw=3, dash=None):
    d = f' stroke-dasharray="{dash}"' if dash else ""
    return (
        f'<line x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}" stroke="{color}" '
        f'stroke-width="{sw}"{d} marker-end="url(#arrow)"/>'
    )


def color_icon(name, x, y, w, h):
    raw = (COLOR_ICON_DIR / f"{name}.svg").read_text()
    svg_start = raw.find("<svg")
    open_end = raw.find(">", svg_start)
    inner = raw[open_end + 1: raw.rfind("</svg>")]
    return (
        f'<svg x="{x}" y="{y}" width="{w}" height="{h}" viewBox="0 0 48 48">'
        f'{inner}</svg>'
    )


def card(x, y, w, h, fill, stroke):
    return (
        rect(x + 2, y + 5, w, h, "#CBD5E1", "none", rx=18, sw=1, opacity=0.45)
        + rect(x, y, w, h, fill, stroke, rx=16, sw=3)
    )


def panel_heading(x, y, label, color):
    return text(x, y, label, 15, color, 600, "start", letter_spacing="1")


def circle_num(cx, cy, n):
    return (
        rect(cx - 31, cy - 31, 62, 62, INK, INK, rx=31, sw=1)
        + text(cx, cy + 9, str(n), 27, "#FFFFFF", 700)
    )


def cpu_chip(x, y, w, h):
    out = []
    pin = max(6, int(w * 0.08))
    for i in range(4):
        yy = y + h * (0.18 + i * 0.22)
        out.append(rect(x - pin, yy, pin, 7, "#C4B5FD", PURPLE, rx=2, sw=1))
        out.append(rect(x + w, yy, pin, 7, "#C4B5FD", PURPLE, rx=2, sw=1))
    for i in range(4):
        xx = x + w * (0.18 + i * 0.22)
        out.append(rect(xx, y - pin, 7, pin, "#C4B5FD", PURPLE, rx=2, sw=1))
        out.append(rect(xx, y + h, 7, pin, "#C4B5FD", PURPLE, rx=2, sw=1))
    out.append(rect(x, y, w, h, "#EDE9FE", PURPLE, rx=14, sw=3))
    out.append(rect(x + w * 0.22, y + h * 0.22, w * 0.56, h * 0.56, "#FFFFFF", PURPLE, rx=8, sw=2))
    out.append(text(x + w / 2, y + h / 2 + 7, "CPU", 17, PURPLE_DARK, 700))
    return "".join(out)


def chip(x, y, w, h, label, fill, stroke, color, fs=20):
    return (
        rect(x, y, w, h, fill, stroke, rx=10, sw=2.5)
        + text(x + w / 2, y + h / 2 + fs * 0.34, label, fs, color, 700)
    )


def badge(x, y, w, h, label, fill, stroke, color, fs=19):
    return chip(x, y, w, h, label, fill, stroke, color, fs)


def stack_cells(x, y, rows, up=False, color=BLUE):
    """rows = [(addr, value, label)] top to bottom."""
    out = []
    h = 38
    for i, (addr, value, label) in enumerate(rows):
        yy = y + i * (h + 7)
        out.append(rect(x, yy, 285, h, "#FFFFFF", "#93C5FD", rx=8, sw=2))
        out.append(text(x + 14, yy + 26, addr, 17, "#1E3A8A", 600, "start"))
        out.append(text(x + 125, yy + 26, value, 17, "#1D4ED8", 700, "start"))
    return "".join(out)


def robot_sleep(x, y):
    # body/head
    out = [
        rect(x + 25, y + 34, 108, 94, "#CCFBF1", TEAL_DARK, rx=22, sw=3),
        line(x + 79, y + 34, x + 79, y + 14, TEAL_DARK, 3),
        rect(x + 72, y + 6, 14, 14, "#FDE047", GOLD, rx=7, sw=2),
        line(x + 52, y + 80, x + 68, y + 80, TEAL_DARK, 3),
        line(x + 88, y + 80, x + 104, y + 80, TEAL_DARK, 3),
        rect(x + 64, y + 96, 30, 7, "#99F6E4", "none", rx=3, sw=1),
        text(x + 148, y + 22, "z", 22, TEAL_DARK, 600),
        text(x + 170, y + 10, "z", 18, TEAL_DARK, 600),
        text(x + 188, y - 2, "z", 14, TEAL_DARK, 600),
    ]
    return "".join(out)


def door(x, y, open_door=False):
    out = [
        rect(x, y, 124, 108, "#CCFBF1", TEAL_DARK, rx=8, sw=3),
        rect(x + 14, y + 16, 96, 92, "#FFFFFF", TEAL_DARK, rx=4, sw=2),
    ]
    if open_door:
        out += [
            rect(x + 14, y + 16, 78, 92, "#5EEAD4", TEAL_DARK, rx=4, sw=2),
            line(x + 92, y + 26, x + 92, y + 102, TEAL_DARK, 3),
            line(x + 100, y + 64, x + 148, y + 64, TEAL_DARK, 3),
            arrow(x + 100, y + 48, x + 148, y + 48, TEAL_DARK, 2.5),
        ]
    else:
        out += [
            line(x + 14, y + 16, x + 14, y + 108, TEAL_DARK, 3),
            line(x + 62, y + 32, x + 62, y + 98, TEAL_DARK, 3),
            rect(x + 76, y + 58, 10, 10, GOLD, GOLD, rx=5, sw=1),
        ]
    return "".join(out)


def hourglass(x, y):
    return (
        f'<g transform="translate({x} {y})">'
        + rect(0, 0, 86, 94, "#FFFFFF", GOLD, rx=12, sw=3)
        + '<path d="M18 14 H68 L44 47 Z" fill="#FDE68A" stroke="#B45309" stroke-width="2"/>'
        + '<path d="M18 80 H68 L44 47 Z" fill="#FDE68A" stroke="#B45309" stroke-width="2"/>'
        + "</g>"
    )


def draw_row(i, active=False, local=0.0):
    y = ROW_TOP + i * (ROW_H + ROW_GAP)
    step, left_h, left_cap, right_h, right_cap = ROWS_DATA[i]
    xL, wL = 205, 550
    xR, wR = 775, 520
    out = []

    # Active glow behind the row
    if active:
        glow = 0.5 + 0.25 * math.sin(2 * math.pi * local)
        out.append(rect(xL - 5, y - 5, wL + 10, ROW_H + 10, "none", "#FACC15", rx=20, sw=8, opacity=0.38 + 0.2 * glow))
        out.append(rect(xR - 5, y - 5, wR + 10, ROW_H + 10, "none", "#FACC15", rx=20, sw=8, opacity=0.38 + 0.2 * glow))
        out.append(rect(69, y + 24, 62, 62, "none", "#FACC15", rx=35, sw=6, opacity=0.45))

    out.append(circle_num(100, y + 55, i + 1))
    out.append(text(100, y + 132, step, 21, INK, 600))
    out.append(card(xL, y, wL, ROW_H, LAVENDER, PURPLE))
    out.append(card(xR, y, wR, ROW_H, MINT, TEAL))
    out.append(panel_heading(xL + 20, y + 28, left_h, PURPLE))
    out.append(panel_heading(xR + 20, y + 28, right_h, TEAL))
    out.append(text(xL + 20, y + 153, left_cap, 15, PURPLE_DARK, 500, "start"))
    out.append(text(xR + 20, y + 153, right_cap, 15, TEAL_DARK, 500, "start"))

    if i == 0:
        out.append(color_icon("alarm-clock", xL + 30, y + 37, 80, 80))
        out.append(line(xL + 118, y + 80, xL + 300, y + 80, "#F97316", 4))
        out.append(arrow(xL + 260, y + 80, xL + 310, y + 80, "#F97316", 4))
        out.append(badge(xL + 315, y + 54, 105, 50, "IRQ0", "#FFF7ED", "#F97316", "#C2410C", 21))
        if active:
            px = xL + 120 + (local * 150)
            out.append(f'<circle cx="{px:.1f}" cy="{y + 80}" r="8" fill="#F97316" stroke="#FFFFFF" stroke-width="2"/>')
        out.append(robot_sleep(xR + 76, y + 8))
    elif i == 1:
        out.append(rect(xL + 28, y + 42, 492, 80, "#FFFFFF", PURPLE, rx=12, sw=2))
        out.append(chip(xL + 45, y + 58, 145, 48, "IRR bit 0 = 0", "#FEE2E2", RED, "#B91C1C", 15))
        out.append(chip(xL + 200, y + 58, 145, 48, "IMR bit 0 = 0", "#FEF3C7", GOLD, "#92400E", 15))
        out.append(chip(xL + 355, y + 58, 145, 48, "ISR = IRQ0", "#DCFCE7", GREEN, "#166534", 16))
        # queue of pending cards on the handler side
        for j, label in enumerate(["IRQ0", "IRQ1", "…"]):
            xx = xR + 34 + j * 96
            yy = y + 58
            out.append(rect(xx, yy, 86, 46, "#FFFFFF", "#5EEAD4", rx=9, sw=2))
            out.append(text(xx + 43, yy + 30, label, 17, TEAL_DARK, 600))
        out.append(arrow(xR + 330, y + 82, xR + 410, y + 82, TEAL_DARK, 2.5))
        out.append(text(xR + 465, y + 88, "waiting", 17, TEAL_DARK, 600))
    elif i == 2:
        out.append(cpu_chip(xL + 42, y + 38, 104, 90))
        out.append(arrow(xL + 160, y + 84, xL + 195, y + 84, PURPLE, 3))
        out.append(rect(xL + 200, y + 46, 210, 56, "#FFFFFF", "#A78BFA", rx=10, sw=2))
        out.append(text(xL + 305, y + 80, "current instruction", 16, PURPLE_DARK, 600))
        out.append(color_icon("checkmark", xL + 430, y + 48, 56, 56))
        out.append(hourglass(xR + 70, y + 34))
        out.append(color_icon("checkmark", xR + 235, y + 46, 54, 54))
        out.append(text(xR + 360, y + 82, "finish first", 17, TEAL_DARK, 600))
    elif i == 3:
        out.append(stack_cells(xL + 90, y + 36, [
            ("0xDFFE", "PCH 08", "PCH"),
            ("0xDFFD", "PCL 23", "PCL"),
        ]))
        out.append(arrow(xL + 48, y + 38, xL + 48, y + 118, BLUE, 4))
        out.append(text(xL + 60, y + 124, "push", 15, BLUE, 600, "start"))
        out.append(text(xL + 405, y + 132, "SP = 0xDFFD", 16, BLUE, 600))
        out.append(door(xR + 115, y + 32, open_door=False))
    elif i == 4:
        out.append(rect(xL + 34, y + 42, 300, 82, "#FFFFFF", GREEN, rx=10, sw=2))
        out.append(text(xL + 54, y + 72, "0x0800", 17, "#166534", 600, "start"))
        out.append(text(xL + 210, y + 72, "0x51", 18, GREEN, 700, "start"))
        out.append(text(xL + 54, y + 108, "0x0801", 17, "#166534", 600, "start"))
        out.append(text(xL + 210, y + 108, "0x08", 18, GREEN, 700, "start"))
        out.append(arrow(xL + 345, y + 84, xL + 405, y + 84, GREEN, 3))
        out.append(badge(xL + 410, y + 57, 120, 48, "PC 0x0851", "#ECFDF5", "#22C55E", "#166534", 16))
        out.append(door(xR + 115, y + 32, open_door=True))
    elif i == 5:
        out.append(cpu_chip(xL + 38, y + 38, 100, 90))
        out.append(arrow(xL + 152, y + 84, xL + 245, y + 84, PURPLE, 3))
        out.append(badge(xL + 250, y + 53, 220, 60, "HANDLER 0x0851", "#FEF3C7", "#F59E0B", "#92400E", 18))
        for j, label in enumerate(["A", "B", "C"]):
            out.append(chip(xR + 40 + j * 62, y + 44, 54, 52, label, "#E0F2FE", "#38BDF8", "#075985", 22))
        out.append(chip(xR + 235, y + 44, 150, 52, "Z C S V", "#FEF3C7", GOLD, "#92400E", 19))
    else:
        out.append(stack_cells(xL + 90, y + 36, [
            ("0xDFFD", "PCL 23", "PCL"),
            ("0xDFFE", "PCH 08", "PCH"),
        ]))
        out.append(arrow(xL + 48, y + 118, xL + 48, y + 38, BLUE, 4))
        out.append(text(xL + 60, y + 124, "pop", 15, BLUE, 600, "start"))
        out.append(text(xL + 405, y + 132, "SP = 0xDFFF", 16, BLUE, 600))
        out.append(color_icon("undo", xR + 60, y + 40, 72, 72))
        out.append(chip(xR + 180, y + 46, 60, 48, "A", "#E0F2FE", "#38BDF8", "#075985", 20))
        out.append(chip(xR + 250, y + 46, 60, 48, "B", "#E0F2FE", "#38BDF8", "#075985", 20))
        out.append(chip(xR + 320, y + 46, 60, 48, "C", "#E0F2FE", "#38BDF8", "#075985", 20))
        out.append(text(xR + 400, y + 86, "restore", 16, TEAL_DARK, 600))

    # Active outline on top
    if active:
        out.append(rect(xL - 3, y - 3, wL + 6, ROW_H + 6, "none", "#FACC15", rx=18, sw=4, opacity=0.95))
        out.append(rect(xR - 3, y - 3, wR + 6, ROW_H + 6, "none", "#FACC15", rx=18, sw=4, opacity=0.95))
        out.append(rect(67, y + 22, 66, 66, "none", "#FACC15", rx=36, sw=4, opacity=0.95))
    return "".join(out)


def cursor(cx, cy):
    # classic pointer with a dark outline and white fill
    return (
        f'<g transform="translate({cx} {cy})">'
        '<path d="M0 0 L0 34 L9 26 L15 40 L21 37 L15 23 L27 23 Z" '
        'fill="#FFFFFF" stroke="#111827" stroke-width="3" stroke-linejoin="round"/>'
        '</g>'
    )


def header():
    return "".join([
        rect(30, 30, 10, 70, TEAL, "none", rx=5, sw=1),
        text(52, 58, "NOVA-8", 22, INK, 700, "start"),
        text(52, 84, "how interrupts work", 14, MUTED, 500, "start"),
        rect(272, 30, 410, 76, PURPLE, "none", rx=14, sw=1),
        rect(846, 30, 410, 76, TEAL, "none", rx=14, sw=1),
        rect(724, 30, 76, 76, INK, "none", rx=38, sw=1),
        text(477, 80, "Hardware", 38, "#FFFFFF", 700),
        text(1051, 80, "Handler", 38, "#FFFFFF", 700),
        text(762, 80, "vs", 27, "#FFFFFF", 700),
        text(477, 131, "what the CPU and devices do", 17, PURPLE, 500),
        text(1051, 131, "what your code must do", 17, TEAL, 500),
    ])


def footer():
    return "".join([
        line(30, 1500, 1294, 1500, "#E2E8F0", 2),
        rect(30, 1521, 38, 38, PURPLE, PURPLE, rx=9, sw=1),
        text(49, 1548, "N", 24, "#FFFFFF", 700),
        text(82, 1548, "NOVA-8", 22, INK, 700, "start"),
        text(1284, 1547, "8-bit CPU · 16-bit address space", 15, MUTED, 500, "end"),
    ])


def render(phase=None):
    out = [
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}" viewBox="0 0 {W} {H}">',
        '<defs>',
        '<marker id="arrow" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse">'
        '<path d="M 0 0 L 10 5 L 0 10 z" fill="#64748B"/></marker>',
        '</defs>',
        f'<rect width="{W}" height="{H}" fill="#FFFFFF"/>',
        header(),
    ]
    for i in range(ROWS):
        active = False
        local = 0.0
        if phase is not None:
            row_pos = (phase % 1.0) * ROWS
            current = min(ROWS - 1, int(row_pos))
            if current == i:
                active = True
                local = row_pos - current
        out.append(draw_row(i, active, local))
    out.append(footer())
    if phase is not None:
        row_pos = (phase % 1.0) * ROWS
        current = min(ROWS - 1, int(row_pos))
        local = row_pos - current
        cy = ROW_TOP + current * (ROW_H + ROW_GAP) + 95
        out.append(cursor(145, cy))
    out.append("</svg>")
    return "\n".join(out)


def main():
    for pattern in ("frame_*.svg", "frame_*.png"):
        for directory in (SVG_DIR, PNG_DIR):
            for old in directory.glob(pattern):
                old.unlink()
    for i in range(FRAMES):
        svg = render(i / FRAMES)
        (SVG_DIR / f"frame_{i:04d}.svg").write_text(svg)
        subprocess.run(["rsvg-convert", "-w", str(W), str(SVG_DIR / f"frame_{i:04d}.svg"),
                        "-o", str(PNG_DIR / f"frame_{i:04d}.png")], check=True)
    (SVG_DIR / "static.svg").write_text(render(None))
    subprocess.run(["rsvg-convert", "-w", str(W), str(SVG_DIR / "static.svg"),
                    "-o", str(OUT / "static.png")], check=True)
    print(f"rendered {FRAMES} frames + static poster")


if __name__ == "__main__":
    main()
