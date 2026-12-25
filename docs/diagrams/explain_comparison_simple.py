#!/usr/bin/env python3
"""Simple 4-slide NOVA-8 CMP/branch explainer (static + animation)."""
from __future__ import annotations

import subprocess
from pathlib import Path

W, H = 1080, 1350
FPS = 20
SLIDE_SECONDS = 3.0
FRAMES = int(FPS * SLIDE_SECONDS * 4)
OUT = Path("/tmp/nova8-compare-simple")
SVG_DIR = OUT / "svg"
PNG_DIR = OUT / "png"
SVG_DIR.mkdir(parents=True, exist_ok=True)
PNG_DIR.mkdir(parents=True, exist_ok=True)
FONT = "Liberation Sans, DejaVu Sans, sans-serif"

SLIDE_COLORS = ["#B45309", "#1D4ED8", "#047857", "#4338CA"]
SLIDE_TITLES = [
    "1 · CMP sets the flags",
    "2 · Signed branches (two's complement)",
    "3 · Unsigned branches",
    "4 · How the branch updates PC",
]


def esc(s):
    return s.replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;")


def text(x, y, s, size=18, color="#0F172A", weight="normal", anchor="middle", **attrs):
    a = " ".join(f'{k.replace("_", "-")}="{v}"' for k, v in attrs.items())
    return f'<text x="{x}" y="{y}" text-anchor="{anchor}" font-family="{FONT}" font-size="{size}" font-weight="{weight}" fill="{color}" {a}>{esc(s)}</text>'


def rect(x, y, w, h, fill, stroke, rx=12, sw=2, opacity=1.0):
    return f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="{rx}" fill="{fill}" stroke="{stroke}" stroke-width="{sw}" opacity="{opacity}"/>'


def arrow(x1, y1, x2, y2, color="#64748B", sw=2):
    return f'<line x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}" stroke="{color}" stroke-width="{sw}" marker-end="url(#arrow)"/>'


def header(n, color, body):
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
        text(60, 70, "NOVA-8 · CMP + branches", 36, "#0F172A", "bold", "start"),
        text(60, 108, "One subtraction, two interpretations", 22, "#475569", "normal", "start"),
        text(1020, 70, f"{n + 1} / 4", 18, "#94A3B8", "bold", "end"),
        text(60, 170, SLIDE_TITLES[n], 31, color, "bold", "start"),
    ]
    return "\n".join(out) + "\n" + body + "\n" + footer(n, color)


def footer(n, color):
    out = []
    for i in range(4):
        x = 60 + i * 240
        fill = color if i == n else "#E2E8F0"
        out.append(f'<rect x="{x}" y="1308" width="220" height="8" rx="4" fill="{fill}"/>')
    out.append(text(60, 1290, "NOVA-8 · 8-bit CPU · 16-bit address space", 14, "#94A3B8", "normal", "start"))
    out.append("</svg>")
    return "\n".join(out)


def slide1(color):
    body = [
        text(60, 222, "A = 127 (0x7F)   B = 255 (0xFF) = −1 signed = 255 unsigned", 19, "#475569", "normal", "start"),
        # A and B boxes
        rect(80, 255, 190, 115, "#FEF3C7", "#B45309", rx=14),
        text(175, 305, "A", 30, "#78350F", "bold"),
        text(175, 340, "0x7F", 21, "#78350F"),
        rect(290, 255, 190, 115, "#FEF3C7", "#B45309", rx=14),
        text(385, 305, "B", 30, "#78350F", "bold"),
        text(385, 340, "0xFF", 21, "#78350F"),
        # ALU and flags
        rect(520, 255, 250, 115, "#FFE4E6", "#BE123C", rx=14),
        text(645, 305, "ALU", 28, "#881337", "bold"),
        text(645, 340, "A − B", 21, "#881337"),
        rect(810, 255, 190, 115, "#FEF3C7", "#B45309", rx=14),
        text(905, 305, "Flags", 24, "#78350F", "bold"),
        text(905, 340, "Z C S V", 20, "#78350F", "bold"),
        arrow(270, 312, 520, 312),
        arrow(480, 312, 520, 312),
        arrow(770, 312, 810, 312),
        # Flag pills
    ]
    flags = [("Z = 0", 80), ("C = 1", 310), ("S = 1", 540), ("V = 1", 770)]
    for label, x in flags:
        body.append(rect(x, 420, 200, 82, "#FFFBEB", "#B45309", rx=16))
        body.append(text(x + 100, 472, label, 27, "#78350F", "bold"))
    body += [
        text(60, 565, "Z = result is zero   ·   C = borrow (A < B unsigned)",
             20, "#78350F", "normal", "start"),
        text(60, 607, "S = sign bit   ·   V = signed overflow",
             20, "#78350F", "normal", "start"),
        rect(80, 670, 920, 100, "#FFFBEB", "#F59E0B", rx=16),
        text(100, 708, "The difference 0x80 is not stored.", 22, "#78350F", "bold", "start"),
        text(100, 744, "Only the flags matter for the branch.", 19, "#78350F", "normal", "start"),
    ]
    return header(0, color, "\n".join(body))


def branch_table(n, color, rows, example, conclusion):
    body = [
        text(60, 222, example, 24, color, "bold", "start"),
    ]
    y = 260
    for op, cond, state in rows:
        taken = state == "taken"
        fill = "#DCFCE7" if taken else "#F1F5F9"
        stroke = "#16A34A" if taken else "#CBD5E1"
        lc = "#166534" if taken else "#64748B"
        body.append(rect(80, y, 920, 88, fill, stroke, rx=12))
        body.append(text(106, y + 55, op, 26, lc, "bold", "start"))
        body.append(text(235, y + 55, cond, 23, lc, "normal", "start"))
        body.append(text(974, y + 55, state, 19, lc, "bold", "end"))
        y += 106
    body += [
        rect(80, 730, 920, 120, "#DCFCE7", "#16A34A", rx=16),
        text(100, 775, conclusion[0], 24, "#166534", "bold", "start"),
        text(100, 815, conclusion[1], 21, "#166534", "normal", "start"),
    ]
    return header(n, color, "\n".join(body))


def slide2(color):
    rows = [
        ("JLT", "S ≠ V", "not taken"),
        ("JGE", "S = V", "taken"),
        ("JGT", "Z = 0 and S = V", "taken"),
        ("JLE", "Z = 1 or S ≠ V", "not taken"),
    ]
    return branch_table(
        1, color, rows,
        "A = 127, B = −1  →  127 > −1",
        ("S = 1, V = 1  →  S = V",
         "JGE and JGT jump; JLT and JLE do not."),
    )


def slide3(color):
    rows = [
        ("JB", "C = 1", "taken"),
        ("JAE", "C = 0", "not taken"),
        ("JA", "C = 0 and Z = 0", "not taken"),
        ("JBE", "C = 1 or Z = 1", "taken"),
    ]
    return branch_table(
        2, color, rows,
        "A = 127, B = 255  →  127 < 255",
        ("C = 1  →  127 < 255",
         "JB and JBE jump; JAE and JA do not."),
    )


def slide4(color):
    body = [
        text(60, 222, "If the condition is true, PC = the 16-bit target.", 22, "#475569", "normal", "start"),
        rect(80, 260, 280, 105, "#EEF2FF", "#818CF8", rx=14),
        text(220, 305, "Fetch branch", 24, "#312E81", "bold"),
        text(220, 337, "3 bytes", 18, "#312E81"),
        rect(400, 260, 280, 105, "#EEF2FF", "#818CF8", rx=14),
        text(540, 305, "Read target", 24, "#312E81", "bold"),
        text(540, 337, "low / high", 18, "#312E81"),
        rect(720, 260, 280, 105, "#FFFFFF", "#4338CA", rx=14),
        text(860, 305, "Condition", 24, "#312E81", "bold"),
        text(860, 337, "true?", 20, "#312E81"),
        arrow(360, 312, 400, 312),
        arrow(680, 312, 720, 312),
        rect(80, 430, 450, 110, "#DCFCE7", "#16A34A", rx=14),
        text(305, 475, "True → PCL = TR, PCH = MDR", 21, "#166534", "bold"),
        text(305, 510, "PC = target", 21, "#166534"),
        rect(570, 430, 430, 110, "#FEE2E2", "#DC2626", rx=14),
        text(785, 475, "False → PC unchanged", 21, "#991B1B", "bold"),
        text(785, 510, "continues after branch", 19, "#991B1B"),
        rect(80, 590, 920, 115, "#FFFBEB", "#F59E0B", rx=16),
        text(100, 632, "Signed uses S / V.  Unsigned uses C.", 25, "#78350F", "bold", "start"),
        text(100, 672, "Z handles equality in both.", 20, "#78350F", "normal", "start"),
        text(60, 780, "CMP sets the flags once; each branch tests its own condition.", 20, "#475569", "normal", "start"),
    ]
    return header(3, color, "\n".join(body))


def render_slide(n, progress=1.0):
    color = SLIDE_COLORS[n]
    if n == 0:
        svg = slide1(color)
    elif n == 1:
        svg = slide2(color)
    elif n == 2:
        svg = slide3(color)
    else:
        svg = slide4(color)
    # Replace the active footer segment with a progress fill.
    seg_x = 60 + n * 240
    fill_w = max(0.0, min(220.0, 220.0 * progress))
    old = f'<rect x="{seg_x}" y="1308" width="220" height="8" rx="4" fill="{color}"/>'
    new = (f'<rect x="{seg_x}" y="1308" width="220" height="8" rx="4" fill="#E2E8F0"/>'
           f'<rect x="{seg_x}" y="1308" width="{fill_w:.2f}" height="8" rx="4" fill="{color}"/>')
    return svg.replace(old, new)


def main():
    at = 0
    for n in range(4):
        for i in range(int(FPS * SLIDE_SECONDS)):
            p = i / (FPS * SLIDE_SECONDS)
            svg = render_slide(n, p)
            (SVG_DIR / f"frame_{at:04d}.svg").write_text(svg)
            subprocess.run(["rsvg-convert", "-w", str(W), str(SVG_DIR / f"frame_{at:04d}.svg"),
                            "-o", str(PNG_DIR / f"frame_{at:04d}.png")], check=True)
            at += 1
    for n in range(4):
        svg = render_slide(n, 1.0)
        (SVG_DIR / f"slide{n+1}.svg").write_text(svg)
        subprocess.run(["rsvg-convert", "-w", str(W), str(SVG_DIR / f"slide{n+1}.svg"),
                        "-o", str(PNG_DIR / f"slide{n+1}.png")], check=True)
    print(f"rendered {at} frames and 4 slides")


if __name__ == "__main__":
    main()
