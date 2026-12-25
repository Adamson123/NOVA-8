#!/usr/bin/env python3
"""Generate a 4:5 NOVA-8 instructional animation (SVG frames + rendered video).

Usage: python3 docs/diagrams/animate_nova8.py
Requires: rsvg-convert, ffmpeg.
"""
from __future__ import annotations

import math
import subprocess
from pathlib import Path

W, H = 1080, 1350
FPS = 20
DURATION = 6.0
FRAMES = int(FPS * DURATION)

OUT = Path("/tmp/nova8-anim")
SVG_DIR = OUT / "svg"
PNG_DIR = OUT / "png"
SVG_DIR.mkdir(parents=True, exist_ok=True)
PNG_DIR.mkdir(parents=True, exist_ok=True)

FONT = "Liberation Sans, DejaVu Sans, sans-serif"

PHASES = {
    "overview": ("#475569", "OVERVIEW", "Fetch → Decode → Execute → Interrupt"),
    "fetch": ("#2563EB", "FETCH", "PC → MAR → RAM → MDR → IR · PC++"),
    "decode": ("#4338CA", "DECODE", "IR → Control Unit → Microprogram → Sequencer"),
    "execute": ("#BE123C", "EXECUTE", "Registers → ALU → result · memory / I/O"),
    "interrupt": ("#BE185D", "INTERRUPT", "Devices → IRQ → Controller → CPU"),
}

# Phase windows (seconds). The loop ends with a short overview.
WINDOWS = [
    ("overview", 0.0, 0.5),
    ("fetch", 0.5, 2.3),
    ("decode", 2.3, 3.5),
    ("execute", 3.5, 4.9),
    ("interrupt", 4.9, 5.8),
    ("overview", 5.8, 6.0),
]


def phase_at(t: float) -> tuple[str, float]:
    for name, start, end in WINDOWS:
        if start <= t < end:
            return name, (t - start) / (end - start) if end > start else 1.0
    return "overview", 1.0


# Boxes: id, x, y, w, h, fill, stroke, rx, label, font size, label colour,
# bold, container (top-left label), label lines (for centred two-line text)
BOXES = [
    dict(id="cpu", x=60, y=210, w=960, h=470, fill="#FFFBEB", stroke="#D97706",
         rx=18, label="CPU", fs=26, lc="#78350F", bold=True, container=True, ly=242),
    dict(id="bus", x=90, y=262, w=900, h=44, fill="#E2E8F0", stroke="#475569",
         rx=8, label="Internal Bus · WBus (16-bit)", fs=17, lc="#1E293B", bold=True),
    dict(id="registers", x=90, y=325, w=420, h=190, fill="#FEF3C7", stroke="#B45309",
         rx=12, label="Registers", fs=18, lc="#78350F", bold=True, container=True, ly=352),
    dict(id="data8", x=110, y=365, w=380, h=45, fill="#FFF7ED", stroke="#F59E0B",
         rx=6, label="A · B · C · MDR · IR · TMP (8-bit)", fs=13, lc="#78350F"),
    dict(id="addr16", x=110, y=416, w=380, h=45, fill="#FFF7ED", stroke="#F59E0B",
         rx=6, label="PC · MAR · SP · TR (16-bit)", fs=13, lc="#78350F"),
    dict(id="flags", x=110, y=467, w=380, h=36, fill="#FFF7ED", stroke="#F59E0B",
         rx=6, label="Flags: Z · C · S · V", fs=12, lc="#78350F"),
    dict(id="cu", x=530, y=325, w=460, h=190, fill="#EEF2FF", stroke="#4338CA",
         rx=12, label="Control Unit", fs=18, lc="#312E81", bold=True, container=True, ly=352),
    dict(id="decoder", x=550, y=365, w=420, h=42, fill="#F5F3FF", stroke="#818CF8",
         rx=6, label="Opcode Decoder", fs=13, lc="#312E81"),
    dict(id="micro", x=550, y=413, w=420, h=42, fill="#F5F3FF", stroke="#818CF8",
         rx=6, label="Microprogram Table (opcode × step)", fs=13, lc="#312E81"),
    dict(id="sequencer", x=550, y=461, w=420, h=42, fill="#F5F3FF", stroke="#818CF8",
         rx=6, label="Sequencer", fs=13, lc="#312E81"),
    dict(id="alu", x=90, y=535, w=420, h=115, fill="#FFE4E6", stroke="#BE123C",
         rx=12, label="ALU", fs=18, lc="#881337", bold=True, container=True, ly=562),
    dict(id="alu_ops", x=110, y=575, w=380, h=55, fill="#FFF1F2", stroke="#FB7185",
         rx=6, label="ADD · SUB · MUL · DIV · AND · OR\nXOR · NOT · INC · DEC · CMP",
         fs=12, lc="#881337"),
    dict(id="memory", x=60, y=720, w=610, h=260, fill="#D1FAE5", stroke="#047857",
         rx=18, label="Memory · 64 KiB", fs=22, lc="#064E3B", bold=True, container=True, ly=750),
    dict(id="rom", x=90, y=765, w=550, h=45, fill="#ECFDF5", stroke="#059669",
         rx=8, label="ROM   0x0000 – 0x07FF", fs=13, lc="#064E3B"),
    dict(id="ram", x=90, y=817, w=550, h=45, fill="#ECFDF5", stroke="#059669",
         rx=8, label="RAM   0x0800 – 0xDFFF", fs=13, lc="#064E3B"),
    dict(id="vram", x=90, y=869, w=550, h=45, fill="#ECFDF5", stroke="#059669",
         rx=8, label="VRAM   0xE000 – 0xFFFF", fs=13, lc="#064E3B"),
    dict(id="vector", x=90, y=921, w=550, h=40, fill="#ECFDF5", stroke="#059669",
         rx=8, label="Interrupt vector table · RAM offset 0", fs=11, lc="#064E3B"),
    dict(id="devices", x=690, y=720, w=330, h=260, fill="#DBEAFE", stroke="#1D4ED8",
         rx=18, label="Devices", fs=22, lc="#1E3A8A", bold=True, container=True, ly=750),
    dict(id="timer", x=710, y=765, w=290, h=55, fill="#EFF6FF", stroke="#2563EB",
         rx=8, label="Timer", fs=14, lc="#1E3A8A"),
    dict(id="keyboard", x=710, y=827, w=290, h=55, fill="#EFF6FF", stroke="#2563EB",
         rx=8, label="Keyboard", fs=14, lc="#1E3A8A"),
    dict(id="disk", x=710, y=889, w=290, h=55, fill="#EFF6FF", stroke="#2563EB",
         rx=8, label="Disk · 256 B sector", fs=13, lc="#1E3A8A"),
    dict(id="interrupts", x=60, y=1010, w=960, h=160, fill="#FCE7F3", stroke="#BE185D",
         rx=18, label="Interrupt Controller", fs=22, lc="#831843", bold=True,
         container=True, ly=1040),
    dict(id="irr", x=90, y=1060, w=280, h=85, fill="#FDF2F8", stroke="#DB2777",
         rx=10, label="IRR · pending", fs=14, lc="#831843"),
    dict(id="imr", x=390, y=1060, w=280, h=85, fill="#FDF2F8", stroke="#DB2777",
         rx=10, label="IMR · mask", fs=14, lc="#831843"),
    dict(id="isr", x=690, y=1060, w=280, h=85, fill="#FDF2F8", stroke="#DB2777",
         rx=10, label="ISR · in service", fs=14, lc="#831843"),
]

ACTIVE = {
    "overview": set(),
    "fetch": {"bus", "registers", "data8", "addr16", "memory", "ram"},
    "decode": {"data8", "cu", "decoder", "micro", "sequencer"},
    "execute": {"registers", "data8", "alu", "alu_ops"},
    "interrupt": {"devices", "timer", "keyboard", "disk", "interrupts", "irr", "imr", "isr", "cu"},
}

# Animated paths.
PATHS = {
    "fetch": [(300, 325), (300, 306), (520, 306), (520, 680), (520, 700), (365, 700),
              (365, 720), (365, 792), (365, 720), (365, 700), (520, 700), (520, 680),
              (520, 306), (300, 306), (300, 365)],
    "decode": [(300, 365), (300, 306), (910, 306), (910, 482)],
    "execute": [(430, 515), (430, 535), (430, 590), (430, 535), (430, 515)],
    "interrupt": [(855, 980), (855, 1010), (60, 1010), (30, 1010), (30, 445), (60, 445)],
}


def path_len(points):
    return sum(math.dist(points[i], points[i + 1]) for i in range(len(points) - 1))


def point_at(points, p):
    p = max(0.0, min(1.0, p))
    total = path_len(points)
    target = total * p
    for i in range(len(points) - 1):
        a, b = points[i], points[i + 1]
        seg = math.dist(a, b)
        if target <= seg or i == len(points) - 2:
            t = 0 if seg == 0 else min(1.0, target / seg)
            return a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t
        target -= seg
    return points[-1]


def path_d(points):
    return "M " + " L ".join(f"{x} {y}" for x, y in points)


def esc(text: str) -> str:
    return text.replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;")


def text(x, y, value, size, color, weight="normal", anchor="middle", **extra):
    attrs = " ".join(f'{k.replace("_", "-")}="{v}"' for k, v in extra.items())
    return (
        f'<text x="{x}" y="{y}" text-anchor="{anchor}" '
        f'font-family="{FONT}" font-size="{size}" font-weight="{weight}" '
        f'fill="{color}" {attrs}>{esc(value)}</text>'
    )


def box(b, active, phase_color):
    x, y, w, h = b["x"], b["y"], b["w"], b["h"]
    fill, stroke, rx = b["fill"], b["stroke"], b["rx"]
    out = [f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="{rx}" '
           f'fill="{fill}" stroke="{stroke}" stroke-width="2"/>']
    if b["id"] in active:
        out.append(f'<rect x="{x-2}" y="{y-2}" width="{w+4}" height="{h+4}" rx="{rx+2}" '
                   f'fill="none" stroke="{phase_color}" stroke-width="10" opacity="0.22"/>')
        out.append(f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="{rx}" '
                   f'fill="none" stroke="{phase_color}" stroke-width="4"/>')
    lines = b["label"].split("\n")
    if b.get("container"):
        out.append(text(x + 22, b.get("ly", y + 30), lines[0], b["fs"], b["lc"],
                        "bold" if b.get("bold") else "normal", anchor="start"))
    else:
        base = y + h / 2 - (len(lines) - 1) * b["fs"] * 0.6 + b["fs"] * 0.35
        for i, line in enumerate(lines):
            out.append(text(x + w / 2, base + i * b["fs"] * 1.2, line, b["fs"], b["lc"],
                            "bold" if b.get("bold") else "normal", "middle"))
    return out


# Static connections.
CONNECTIONS = [
    # CPU -> memory
    ([(520, 680), (520, 700), (365, 700), (365, 720)], "#64748B", 3, None, True),
    # CPU -> devices
    ([(855, 680), (855, 720)], "#64748B", 3, None, True),
    # devices -> interrupt controller
    ([(855, 980), (855, 1010)], "#64748B", 3, None, True),
    # interrupt controller -> CPU (left margin)
    ([(60, 1090), (30, 1090), (30, 445), (60, 445)], "#64748B", 3, None, True),
    # internal bus spine
    ([(520, 306), (520, 680)], "#94A3B8", 3, "6 5", False),
    # registers -> ALU
    ([(300, 515), (300, 535)], "#64748B", 3, None, True),
    # control unit -> ALU
    ([(760, 515), (760, 525), (300, 525), (300, 535)], "#64748B", 3, "3 4", True),
]

CONNECTION_LABELS = [
    (440, 694, "address / data", 12, "#475569", "middle", None),
    (870, 700, "I/O ports", 12, "#475569", "start", None),
    (870, 998, "IRQ", 12, "#475569", "start", None),
    (40, 760, "IRQ / vector", 12, "#831843", "middle", "rotate(-90 40 760)"),
    (520, 518, "control", 11, "#475569", "middle", None),
]

LEGEND = [
    ("CPU", "#FEF3C7", "#B45309"),
    ("Control", "#EEF2FF", "#4338CA"),
    ("ALU", "#FFE4E6", "#BE123C"),
    ("Memory", "#D1FAE5", "#047857"),
    ("Devices", "#DBEAFE", "#1D4ED8"),
    ("Interrupts", "#FCE7F3", "#BE185D"),
    ("Bus", "#E2E8F0", "#475569"),
]


def render_frame(t: float) -> str:
    phase, p = phase_at(t)
    color, phase_title, phase_detail = PHASES[phase]
    active = ACTIVE[phase]

    out = [
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}" viewBox="0 0 {W} {H}">',
        '<defs>',
        '<pattern id="grid" width="40" height="40" patternUnits="userSpaceOnUse">'
        '<path d="M40 0H0V40" fill="none" stroke="#E2E8F0" stroke-width="1"/></pattern>',
        '<marker id="arrow-gray" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse">'
        '<path d="M 0 0 L 10 5 L 0 10 z" fill="#64748B"/></marker>',
        '</defs>',
        f'<rect width="{W}" height="{H}" fill="#F8FAFC"/>',
        f'<rect width="{W}" height="{H}" fill="url(#grid)" opacity="0.45"/>',
    ]

    # Header
    out.append(text(60, 72, "NOVA-8", 52, "#0F172A", "bold", "start"))
    out.append(text(60, 108, "8-bit CPU · 16-bit addressing", 22, "#475569", "normal", "start"))

    # Phase pills
    pill_specs = [("overview", "OVERVIEW"), ("fetch", "1 FETCH"), ("decode", "2 DECODE"),
                  ("execute", "3 EXECUTE"), ("interrupt", "4 INTERRUPT")]
    for i, (name, label) in enumerate(pill_specs):
        if name == "overview":
            continue
        idx = i - 1
        px = 60 + idx * 240
        active_pill = name == phase
        fill = color if active_pill else "#E2E8F0"
        txt = "#FFFFFF" if active_pill else "#475569"
        out.append(f'<rect x="{px}" y="145" width="220" height="40" rx="20" fill="{fill}"/>')
        out.append(text(px + 110, 171, label, 16, txt, "bold"))

    # Boxes with labels and highlights
    for b in BOXES:
        out.extend(box(b, active, color))

    # Static connections
    for points, stroke, width, dash, arrow in CONNECTIONS:
        d = path_d(points)
        marker = ' marker-end="url(#arrow-gray)"' if arrow else ""
        dash_attr = f' stroke-dasharray="{dash}"' if dash else ""
        out.append(f'<path d="{d}" fill="none" stroke="{stroke}" stroke-width="{width}" '
                   f'stroke-linecap="round" stroke-linejoin="round"{dash_attr}{marker}/>')

    for x, y, label, size, color_label, anchor, transform in CONNECTION_LABELS:
        tr = f' transform="{transform}"' if transform else ""
        out.append(f'<text x="{x}" y="{y}" text-anchor="{anchor}" font-family="{FONT}" '
                   f'font-size="{size}" fill="{color_label}"{tr}>{esc(label)}</text>')

    # Animated path + dot
    if phase in PATHS:
        points = PATHS[phase]
        out.append(f'<path d="{path_d(points)}" fill="none" stroke="{color}" '
                   f'stroke-width="4" stroke-dasharray="10 8" opacity="0.28" '
                   f'stroke-linecap="round" stroke-linejoin="round"/>')
        dx, dy = point_at(points, p)
        out.append(f'<circle cx="{dx:.1f}" cy="{dy:.1f}" r="18" fill="{color}" opacity="0.18"/>')
        out.append(f'<circle cx="{dx:.1f}" cy="{dy:.1f}" r="8" fill="{color}" '
                   f'stroke="#FFFFFF" stroke-width="2"/>')

    # Legend
    for i, (label, fill, stroke) in enumerate(LEGEND):
        lx = 60 + i * 140
        out.append(f'<rect x="{lx}" y="1208" width="16" height="16" rx="4" '
                   f'fill="{fill}" stroke="{stroke}" stroke-width="1.5"/>')
        out.append(text(lx + 24, 1222, label, 12, "#475569", "normal", "start"))

    # Bottom phase caption
    out.append(text(60, 1272, phase_title, 30, color, "bold", "start"))
    out.append(text(60, 1306, phase_detail, 18, "#475569", "normal", "start"))

    out.append("</svg>")
    return "\n".join(out)


def main():
    for i in range(FRAMES):
        t = i / FPS
        svg = render_frame(t)
        svg_path = SVG_DIR / f"frame_{i:04d}.svg"
        png_path = PNG_DIR / f"frame_{i:04d}.png"
        svg_path.write_text(svg)
        subprocess.run(["rsvg-convert", "-w", str(W), str(svg_path), "-o", str(png_path)],
                       check=True)
    print(f"rendered {FRAMES} frames into {PNG_DIR}")


if __name__ == "__main__":
    main()
