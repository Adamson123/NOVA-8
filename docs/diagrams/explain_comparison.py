#!/usr/bin/env python3
"""Generate a 4:5 NOVA-8 comparison/branch explainer (static + animation)."""
from __future__ import annotations

import math
import subprocess
from pathlib import Path

W, H = 1080, 1350
FPS = 20
DURATION = 8.4
FRAMES = int(FPS * DURATION)
OUT = Path("/tmp/nova8-compare-anim")
SVG_DIR = OUT / "svg"
PNG_DIR = OUT / "png"
SVG_DIR.mkdir(parents=True, exist_ok=True)
PNG_DIR.mkdir(parents=True, exist_ok=True)
FONT = "Liberation Sans, DejaVu Sans, sans-serif"

PHASES = {
    "overview": ("#475569", "OVERVIEW", "CMP → flags → branch decision → PC update"),
    "cmp": ("#B45309", "CMP", "A − B sets Z · C · S · V; the difference is not stored"),
    "signed": ("#1D4ED8", "SIGNED", "127 vs −1: S = V → JGE / JGT; S ≠ V → JLT / JLE"),
    "unsigned": ("#047857", "UNSIGNED", "127 vs 255: C = 1 → JB / JBE; C = 0 → JAE / JA"),
    "branch": ("#4338CA", "BRANCH", "Fetch target → test flags → conditionally load PCL / PCH"),
}
WINDOWS = [
    ("overview", 0.0, 0.6),
    ("cmp", 0.6, 2.4),
    ("signed", 2.4, 4.4),
    ("unsigned", 4.4, 6.4),
    ("branch", 6.4, 8.2),
    ("overview", 8.2, 8.4),
]


def phase_at(t):
    for name, a, b in WINDOWS:
        if a <= t < b:
            return name, (t - a) / (b - a)
    return "overview", 1.0


def esc(s):
    return s.replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;")


def text(x, y, s, size=14, color="#0F172A", weight="normal", anchor="middle", **attrs):
    a = " ".join(f'{k.replace("_", "-")}="{v}"' for k, v in attrs.items())
    return (
        f'<text x="{x}" y="{y}" text-anchor="{anchor}" font-family="{FONT}" '
        f'font-size="{size}" font-weight="{weight}" fill="{color}" {a}>{esc(s)}</text>'
    )


def rect(x, y, w, h, fill, stroke, rx=8, sw=2, opacity=1.0):
    return (
        f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="{rx}" '
        f'fill="{fill}" stroke="{stroke}" stroke-width="{sw}" opacity="{opacity}"/>'
    )


def arrow(x1, y1, x2, y2, color="#64748B", dashed=False, sw=2):
    dash = ' stroke-dasharray="5 4"' if dashed else ""
    return (
        f'<line x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}" stroke="{color}" '
        f'stroke-width="{sw}"{dash} marker-end="url(#arrow)"/>'
    )


def section(x, y, w, h, fill, stroke, label, lc, active_color=None, active=False):
    out = []
    out.append(rect(x, y, w, h, fill, stroke, rx=16, sw=2))
    if active:
        out.append(rect(x - 3, y - 3, w + 6, h + 6, "none", active_color, rx=19, sw=9, opacity=0.2))
        out.append(rect(x, y, w, h, "none", active_color, rx=16, sw=4))
    out.append(text(x + 20, y + 31, label, 17, lc, "bold", "start"))
    return out


def row(x, y, w, op, cond, base_stroke, state=None):
    if state == "taken":
        fill, stroke, lc, note = "#DCFCE7", "#16A34A", "#166534", "taken"
    elif state == "not":
        fill, stroke, lc, note = "#F1F5F9", "#CBD5E1", "#94A3B8", "not taken"
    else:
        fill, stroke, lc, note = "#FFFFFF", base_stroke, "#0F172A", ""
    out = [rect(x, y, w, 42, fill, stroke, rx=8, sw=1.5)]
    out.append(text(x + 16, y + 27, op, 15, lc, "bold", "start"))
    out.append(text(x + 95, y + 27, cond, 14, lc, "normal", "start"))
    if note:
        out.append(text(x + w - 14, y + 27, note, 11, lc, "normal", "end"))
    return out


def path_point(points, p):
    p = max(0.0, min(1.0, p))
    total = sum(math.dist(points[i], points[i + 1]) for i in range(len(points) - 1))
    target = total * p
    for i in range(len(points) - 1):
        a, b = points[i], points[i + 1]
        seg = math.dist(a, b)
        if target <= seg or i == len(points) - 2:
            t = 0 if seg == 0 else min(1.0, target / seg)
            return a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t
        target -= seg
    return points[-1]


def render(t):
    phase, p = phase_at(t)
    color, title, detail = PHASES[phase]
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
    ]

    # Header
    out.append(text(60, 68, "NOVA-8 · CMP + conditional branches", 38, "#0F172A", "bold", "start"))
    out.append(text(60, 104, "Signed vs unsigned comparison on 8-bit A and B", 20, "#475569", "normal", "start"))

    # 1 CMP
    cmp_active = phase == "cmp"
    out += section(60, 135, 960, 175, "#FFF7ED", "#B45309",
                   "1 · CMP: A − B sets four flags", "#78350F", color, cmp_active)
    for x, y, name in [(90, 176, "A"), (90, 236, "B")]:
        out.append(rect(x, y, 160, 54, "#FEF3C7", "#B45309", rx=10, sw=2))
        if cmp_active:
            out.append(rect(x - 2, y - 2, 164, 58, "none", color, rx=12, sw=8, opacity=0.22))
            out.append(rect(x, y, 160, 54, "none", color, rx=10, sw=3))
        out.append(text(x + 80, y + 30, name, 22, "#78350F", "bold"))
        out.append(text(x + 80, y + 49, "8-bit", 12, "#78350F"))
    out.append(rect(330, 180, 260, 84, "#FFE4E6", "#BE123C", rx=10, sw=2))
    if cmp_active:
        out.append(rect(328, 178, 264, 88, "none", color, rx=12, sw=8, opacity=0.22))
        out.append(rect(330, 180, 260, 84, "none", color, rx=10, sw=3))
    out.append(text(460, 222, "ALU: A − B", 18, "#881337", "bold"))
    out.append(text(460, 244, "result not stored", 12, "#881337"))
    out.append(rect(650, 180, 280, 84, "#FEF3C7", "#B45309", rx=10, sw=2))
    if cmp_active:
        out.append(rect(648, 178, 284, 88, "none", color, rx=12, sw=8, opacity=0.22))
        out.append(rect(650, 180, 280, 84, "none", color, rx=10, sw=3))
    out.append(text(790, 208, "Flags", 16, "#78350F", "bold"))
    out.append(text(790, 242, "Z   C   S   V", 21, "#78350F", "bold"))
    out.append(arrow(250, 203, 330, 203))
    out.append(arrow(250, 263, 330, 263))
    out.append(arrow(590, 222, 650, 222))
    out.append(text(80, 303, "Z = zero · C = borrow (A < B unsigned) · S = sign · V = signed overflow", 14, "#78350F", "normal", "start"))

    # 2 Signed / unsigned tables
    signed_active = phase == "signed"
    out += section(60, 330, 470, 255, "#EFF6FF", "#1D4ED8",
                   "2a · Signed branches (two's complement)", "#1E3A8A", color, signed_active)
    signed_rows = [
        ("JLT", "S ≠ V"),
        ("JGE", "S = V"),
        ("JGT", "Z = 0 and S = V"),
        ("JLE", "Z = 1 or S ≠ V"),
    ]
    signed_states = {"JLT": "not", "JGE": "taken", "JGT": "taken", "JLE": "not"}
    for i, (op, cond) in enumerate(signed_rows):
        state = signed_states[op] if signed_active else None
        out += row(80, 375 + i * 46, 430, op, cond, "#BFDBFE", state)

    unsigned_active = phase == "unsigned"
    out += section(550, 330, 470, 255, "#ECFDF5", "#047857",
                   "2b · Unsigned branches", "#064E3B", color, unsigned_active)
    unsigned_rows = [
        ("JB", "C = 1"),
        ("JAE", "C = 0"),
        ("JA", "C = 0 and Z = 0"),
        ("JBE", "C = 1 or Z = 1"),
    ]
    unsigned_states = {"JB": "taken", "JAE": "not", "JA": "not", "JBE": "taken"}
    for i, (op, cond) in enumerate(unsigned_rows):
        state = unsigned_states[op] if unsigned_active else None
        out += row(570, 375 + i * 46, 430, op, cond, "#A7F3D0", state)

    # 3 Worked examples
    card_active = phase in ("signed", "unsigned")
    for x, title_card, lines, highlight in [
        (60, "3 · Example: A = 127, B = 255 (−1)", [
            "0x7F − 0xFF = 0x80   (result not stored)",
            "Flags:  Z = 0   C = 1   S = 1   V = 1",
            "Signed:  S = V → JGE / JGT taken; JLT / JLE not",
            "Unsigned:  C = 1 → JB / JBE taken; JAE / JA not",
        ], card_active),
        (550, "A = 10, B = 20", [
            "0x0A − 0x14 = 0xF6",
            "Flags:  Z = 0   C = 1   S = 1   V = 0",
            "Signed:  S ≠ V → JLT / JLE taken; JGE / JGT not",
            "Unsigned:  C = 1 → JB / JBE taken; JAE / JA not",
        ], False),
    ]:
        out.append(rect(x, 610, 470, 200, "#FFFFFF", "#CBD5E1", rx=14, sw=1.5))
        if highlight:
            out.append(rect(x - 2, 608, 474, 204, "none", color, rx=16, sw=8, opacity=0.2))
            out.append(rect(x, 610, 470, 200, "none", color, rx=14, sw=3))
        out.append(text(x + 20, 640, title_card, 16, "#0F172A", "bold", "start"))
        for j, line in enumerate(lines):
            out.append(text(x + 20, 674 + j * 31, line, 13 if j else 14,
                            "#B45309" if j == 1 else ("#1D4ED8" if j == 2 else ("#047857" if j == 3 else "#475569")),
                            "bold" if j == 1 else "normal", "start"))

    # 4 Branch execution
    branch_active = phase == "branch"
    out += section(60, 840, 960, 260, "#F5F3FF", "#4338CA",
                   "4 · How a conditional branch updates PC", "#312E81", color, branch_active)
    def node(x, y, w, h, fill, stroke, lines, fs=13, lc="#312E81", active=False):
        o = [rect(x, y, w, h, fill, stroke, rx=10, sw=2)]
        if active:
            o.append(rect(x - 2, y - 2, w + 4, h + 4, "none", color, rx=12, sw=8, opacity=0.2))
            o.append(rect(x, y, w, h, "none", color, rx=10, sw=3))
        for k, line in enumerate(lines):
            o.append(text(x + w / 2, y + 23 + k * 17, line, fs, lc, "bold" if k == 0 else "normal"))
        return o
    out += node(90, 905, 190, 80, "#EEF2FF", "#818CF8", ["Fetch branch", "3 bytes"], 14, active=branch_active)
    out += node(320, 905, 230, 80, "#EEF2FF", "#818CF8", ["Read target", "low → TR · high → MDR"], 13, active=branch_active)
    out += node(600, 900, 170, 90, "#FFFFFF", "#4338CA", ["Condition", "true?"], 15, active=branch_active)
    true_active = branch_active
    out += node(800, 885, 190, 58, "#DCFCE7", "#16A34A", ["True", "PCL ← TR · PCH ← MDR"], 12, "#166534", true_active)
    out += node(800, 955, 190, 58, "#FEE2E2", "#DC2626", ["False", "PC unchanged · continue"], 12, "#991B1B",
                False)
    out.append(arrow(280, 945, 320, 945))
    out.append(arrow(550, 945, 600, 945))
    out.append(arrow(770, 930, 800, 914))
    out.append(text(785, 922, "yes", 11, "#166534", "bold", "end"))
    out.append(arrow(770, 962, 800, 984))
    out.append(text(785, 978, "no", 11, "#991B1B", "bold", "end"))
    out.append(text(90, 1080, "CMP = 5 microsteps (fetch → AluCmp → Clr)   ·   Branch = 11 microsteps (fetch → read target → conditional PC load → Clr)", 11, "#475569", "normal", "start"))

    # Callout + phase caption
    out.append(rect(60, 1130, 960, 75, "#FFFBEB", "#F59E0B", rx=12, sw=1.5))
    out.append(text(80, 1159, "CMP never stores the difference — it only sets flags.", 15, "#78350F", "bold", "start"))
    out.append(text(80, 1184, "A conditional branch changes PC only if its condition is true.", 14, "#78350F", "normal", "start"))
    out.append(text(60, 1258, title, 30, color, "bold", "start"))
    out.append(text(60, 1294, detail, 17, "#475569", "normal", "start"))
    out.append("</svg>")
    return "\n".join(out)


def render_point(points, p, color):
    x, y = path_point(points, p)
    return (
        f'<circle cx="{x:.1f}" cy="{y:.1f}" r="18" fill="{color}" opacity="0.18"/>'
        f'<circle cx="{x:.1f}" cy="{y:.1f}" r="8" fill="{color}" stroke="#FFFFFF" stroke-width="2"/>'
    )


def render_frame(t):
    html = render(t)
    phase, p = phase_at(t)
    color = PHASES[phase][0]
    # inject moving dots just before the closing svg
    extra = []
    if phase == "cmp":
        extra.append(render_point([(170, 203), (330, 203), (460, 222), (650, 222)], p, color))
    if phase == "branch":
        extra.append(render_point([(185, 945), (320, 945), (435, 945), (600, 945), (685, 940), (800, 914)], p, color))
    return html.replace("</svg>", "\n".join(extra) + "\n</svg>")


def main():
    for i in range(FRAMES):
        svg = render_frame(i / FPS)
        svg_path = SVG_DIR / f"frame_{i:04d}.svg"
        png_path = PNG_DIR / f"frame_{i:04d}.png"
        svg_path.write_text(svg)
        subprocess.run(["rsvg-convert", "-w", str(W), str(svg_path), "-o", str(png_path)], check=True)
    print(f"rendered {FRAMES} frames into {PNG_DIR}")


if __name__ == "__main__":
    main()
