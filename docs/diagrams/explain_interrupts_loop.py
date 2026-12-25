#!/usr/bin/env python3
"""Single-scene looping NOVA-8 interrupt detour animation."""
from __future__ import annotations

import math
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))

from explain_comparison_simple import (
    H,
    W,
    arrow,
    icon,
    icon_badge,
    rect,
    text,
)

FPS = 20
DURATION = 15.0
FRAMES = int(FPS * DURATION)
OUT = Path("/tmp/nova8-interrupt-loop")
SVG_DIR = OUT / "svg"
PNG_DIR = OUT / "png"
SVG_DIR.mkdir(parents=True, exist_ok=True)
PNG_DIR.mkdir(parents=True, exist_ok=True)

TOKEN_KEYS = [
    (0.00, (385.0, 320.0)),
    (0.12, (385.0, 320.0)),
    (0.18, (190.0, 430.0)),
    (0.26, (320.0, 535.0)),
    (0.40, (320.0, 535.0)),
    (0.46, (270.0, 770.0)),
    (0.58, (440.0, 875.0)),
    (0.66, (440.0, 875.0)),
    (0.72, (880.0, 875.0)),
    (0.82, (880.0, 875.0)),
    (0.88, (890.0, 640.0)),
    (0.92, (1020.0, 535.0)),
    (0.94, (1020.0, 535.0)),
    (0.97, (890.0, 390.0)),
    (0.99, (385.0, 390.0)),
    (1.00, (385.0, 320.0)),
]


def token_at(phase):
    phase = max(0.0, min(1.0, phase))
    for i in range(len(TOKEN_KEYS) - 1):
        p0, (x0, y0) = TOKEN_KEYS[i]
        p1, (x1, y1) = TOKEN_KEYS[i + 1]
        if phase <= p1:
            if p1 == p0:
                return x0, y0
            t = (phase - p0) / (p1 - p0)
            return x0 + (x1 - x0) * t, y0 + (y1 - y0) * t
    return TOKEN_KEYS[-1][1]


def active_phase(phase):
    if phase < 0.12 or phase >= 0.96:
        return "main"
    if phase < 0.40:
        return "controller"
    if phase < 0.66:
        return "save"
    if phase < 0.82:
        return "vector"
    return "handler"


def pulse(phase):
    return 0.72 + 0.28 * (0.5 + 0.5 * math.sin(2 * math.pi * phase * 2))


def glow(x, y, w, h, color, color_phase):
    return (
        f'<rect x="{x - 4}" y="{y - 4}" width="{w + 8}" height="{h + 8}" rx="20" '
        f'fill="none" stroke="{color}" stroke-width="7" opacity="{0.23 * color_phase:.3f}"/>'
        f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="16" '
        f'fill="none" stroke="{color}" stroke-width="3" opacity="{0.85 * color_phase:.3f}"/>'
    )


def line(x1, y1, x2, y2, color="#047857", sw=2):
    return f'<line x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}" stroke="{color}" stroke-width="{sw}"/>'


def polyline(points, color="#047857", sw=2):
    pts = " ".join(f"{x},{y}" for x, y in points)
    return f'<polyline points="{pts}" fill="none" stroke="{color}" stroke-width="{sw}" marker-end="url(#arrow)"/>'


def render(phase):
    phase = max(0.0, min(1.0, phase))
    active = active_phase(phase)
    glow_phase = pulse(phase)
    if phase < 0.40:
        pc, sp = "0x0823", "0xDFFF"
    elif phase < 0.66:
        pc, sp = "0x0823", "0xDFFD"
    elif phase < 0.96:
        pc, sp = "0x0851", "0xDFFD"
    else:
        pc, sp = "0x0823", "0xDFFF"

    out = [
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}" viewBox="0 0 {W} {H}">',
        '<defs>',
        '<pattern id="grid" width="40" height="40" patternUnits="userSpaceOnUse">'
        '<path d="M40 0H0V40" fill="none" stroke="#E2E8F0" stroke-width="1"/></pattern>',
        '<marker id="arrow" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse">'
        '<path d="M 0 0 L 10 5 L 0 10 z" fill="#64748B"/></marker>',
        '</defs>',
        f'<rect width="{W}" height="{H}" fill="#F8FAFC"/>',
        f'<rect width="{W}" height="{H}" fill="url(#grid)" opacity="0.45"/>',
        icon_badge(60, 36, "#B45309", "bell-ring"),
        text(120, 70, "NOVA-8 · The interrupt detour", 36, "#0F172A", "bold", "start"),
        text(120, 108, "One IRQ. Finish the instruction. Save PC. Run the handler. RET.", 19, "#475569", "normal", "start"),
        text(1020, 70, "ONE SCENE · LOOP", 16, "#94A3B8", "bold", "end"),
    ]

    # Main execution track
    out.append(text(80, 195, "MAIN PROGRAM", 18, "#64748B", "bold", "start"))
    for x, addr in [(80, "0x0820"), (290, "0x0823"), (500, "0x0826"), (710, "0x0829")]:
        out.append(rect(x, 220, 190, 90, "#EEF2FF", "#4338CA", rx=14))
        out.append(text(x + 95, 276, addr, 23, "#312E81", "bold"))
    if active == "main":
        out.append(glow(290, 220, 190, 90, "#B45309", glow_phase))

    # IRQ branch + RET path
    out.append(arrow(385, 310, 190, 430))
    out.append(icon("bell-ring", 238, 338, 22, "#B45309"))
    out.append(text(300, 365, "IRQ", 18, "#B45309", "bold"))
    out.append(polyline([(890, 430), (890, 390), (385, 390), (385, 310)]))
    out.append(text(650, 378, "RET → 0x0823", 18, "#047857", "bold"))

    # CPU
    out.append(rect(380, 430, 320, 210, "#F8FAFC", "#0F172A", rx=18))
    out.append(icon("cpu", 400, 446, 24, "#0F172A"))
    out.append(text(540, 480, "CPU", 25, "#0F172A", "bold"))
    out.append(text(540, 530, f"PC = {pc}", 22, "#1D4ED8", "bold"))
    out.append(text(540, 568, f"SP = {sp}", 22, "#1D4ED8", "bold"))
    out.append(text(540, 608, "accept IRQ between instructions", 16, "#64748B"))

    # IRQ controller
    out.append(rect(60, 430, 260, 210, "#F5F3FF", "#4338CA", rx=18))
    out.append(icon("workflow", 80, 446, 24, "#4338CA"))
    out.append(text(190, 480, "IRQ controller", 21, "#312E81", "bold"))
    out.append(text(190, 520, "IRR bit 0 = 1", 18, "#4338CA"))
    out.append(text(190, 554, "IMR bit 0 = 0", 18, "#4338CA"))
    out.append(text(190, 588, "ISR = 0", 18, "#4338CA"))
    if active == "controller":
        out.append(glow(60, 430, 260, 210, "#4338CA", glow_phase))

    # Handler
    out.append(rect(760, 430, 260, 210, "#FEF3C7", "#B45309", rx=18))
    out.append(icon("bell-ring", 780, 446, 24, "#B45309"))
    out.append(text(890, 480, "Handler", 21, "#78350F", "bold"))
    out.append(text(890, 530, "PC = 0x0851", 21, "#B45309", "bold"))
    out.append(text(890, 575, "RET", 21, "#78350F", "bold"))
    if active == "handler":
        out.append(glow(760, 430, 260, 210, "#B45309", glow_phase))

    # Save PC
    out.append(rect(100, 770, 340, 210, "#EFF6FF", "#1D4ED8", rx=18))
    out.append(icon("layers", 120, 786, 24, "#1D4ED8"))
    out.append(text(270, 820, "Save PC", 21, "#1E3A8A", "bold"))
    out.append(text(270, 860, "SP 0xDFFF → 0xDFFD", 18, "#1D4ED8", "bold"))
    out.append(text(270, 900, "0xDFFE  08  (PCH)", 18, "#1D4ED8"))
    out.append(text(270, 935, "0xDFFD  23  (PCL)", 18, "#1D4ED8"))
    if active == "save":
        out.append(glow(100, 770, 340, 210, "#1D4ED8", glow_phase))

    # Vector table
    out.append(rect(500, 770, 380, 210, "#F0FDF4", "#047857", rx=18))
    out.append(icon("route", 520, 786, 24, "#047857"))
    out.append(text(690, 820, "Vector @ 0x0800", 21, "#064E3B", "bold"))
    out.append(text(690, 860, "IRQ0: 0x0800 / 0x0801", 17, "#047857"))
    out.append(text(690, 900, "51, 08 → 0x0851", 19, "#047857", "bold"))
    out.append(text(690, 940, "PC = 0x0851", 18, "#064E3B", "bold"))
    if active == "vector":
        out.append(glow(500, 770, 380, 210, "#047857", glow_phase))

    # Connector arrows
    out.append(arrow(190, 640, 270, 770))
    out.append(arrow(440, 875, 500, 875))
    out.append(arrow(700, 770, 890, 640))

    # Caption
    out.append(rect(60, 1030, 960, 120, "#FFFBEB", "#F59E0B", rx=16))
    out.append(text(80, 1072, "IRQ waits for the current instruction to finish.", 21, "#78350F", "bold", "start"))
    out.append(text(80, 1110, "RET restores the PC; the handler preserves A / B / C and flags.", 18, "#78350F", "normal", "start"))

    # Moving token
    tx, ty = token_at(phase)
    out.append(f'<circle cx="{tx:.1f}" cy="{ty:.1f}" r="18" fill="#B45309" opacity="0.18"/>')
    out.append(f'<circle cx="{tx:.1f}" cy="{ty:.1f}" r="8" fill="#B45309" stroke="#FFFFFF" stroke-width="2"/>')

    # Loop progress
    out.append('<rect x="60" y="1308" width="960" height="8" rx="4" fill="#E2E8F0"/>')
    out.append(f'<rect x="60" y="1308" width="{960 * phase:.1f}" height="8" rx="4" fill="#B45309"/>')
    out.append(text(60, 1290, "NOVA-8 · 8-bit CPU · 16-bit address space", 14, "#94A3B8", "normal", "start"))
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
    (SVG_DIR / "poster.svg").write_text(render(0.0))
    subprocess.run(["rsvg-convert", "-w", str(W), str(SVG_DIR / "poster.svg"),
                    "-o", str(OUT / "poster.png")], check=True)
    print(f"rendered {FRAMES} frames + poster")


if __name__ == "__main__":
    main()
