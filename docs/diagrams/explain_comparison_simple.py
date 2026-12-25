#!/usr/bin/env python3
"""Simple 4-slide NOVA-8 CMP/branch explainer (static + animation)."""
from __future__ import annotations

import math
import subprocess
from pathlib import Path

W, H = 1080, 1350
FPS = 20
SLIDE_SECONDS = 5.0
ANIM_SECONDS = 3.0
FRAMES = int(FPS * SLIDE_SECONDS * 5)
OUT = Path("/tmp/nova8-compare-simple")
SVG_DIR = OUT / "svg"
PNG_DIR = OUT / "png"
SVG_DIR.mkdir(parents=True, exist_ok=True)
PNG_DIR.mkdir(parents=True, exist_ok=True)
FONT = "Liberation Sans, DejaVu Sans, sans-serif"
ICON_DIR = Path(__file__).parent / "icons"

SLIDE_COLORS = ["#0F172A", "#B45309", "#1D4ED8", "#047857", "#4338CA"]
SLIDE_TITLES = [
    "1 · Same CMP. Two answers.",
    "2 · CMP = Compare (A − B) → sets flags",
    "3 · Signed branches (two's complement)",
    "4 · Unsigned branches",
    "5 · How the branch updates PC",
]
SLIDE_ICONS = ["lightbulb", "scale", "git-branch", "git-branch", "split"]


def clamp(x):
    return max(0.0, min(1.0, x))


def seg(p, a, b):
    if b <= a:
        return 1.0 if p >= b else 0.0
    return clamp((p - a) / (b - a))


def ease(p):
    return 1.0 - (1.0 - p) ** 3


def group(content, opacity=1.0, dx=0.0, dy=0.0):
    if opacity <= 0.001:
        return ""
    return f'<g opacity="{opacity:.3f}" transform="translate({dx:.2f} {dy:.2f})">{content}</g>'


def icon_inner(name):
    raw = (ICON_DIR / f"{name}.svg").read_text()
    svg_start = raw.find("<svg")
    open_end = raw.find(">", svg_start)
    return raw[open_end + 1: raw.rfind("</svg>")]


def icon(name, x, y, size=24, color="#0F172A", sw=2):
    inner = icon_inner(name)
    return (
        f'<svg x="{x}" y="{y}" width="{size}" height="{size}" viewBox="0 0 24 24" '
        f'fill="none" stroke="{color}" stroke-width="{sw}" stroke-linecap="round" '
        f'stroke-linejoin="round">{inner}</svg>'
    )


def icon_badge(x, y, color, name, size=44):
    out = [rect(x, y, size, size, "#FFFFFF", color, rx=12, sw=2)]
    offset = (size - 24) / 2
    out.append(icon(name, x + offset, y + offset, 24, color))
    return "".join(out)


def esc(s):
    return s.replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;")


def text(x, y, s, size=18, color="#0F172A", weight="normal", anchor="middle", **attrs):
    a = " ".join(f'{k.replace("_", "-")}="{v}"' for k, v in attrs.items())
    return (
        f'<text x="{x}" y="{y}" text-anchor="{anchor}" font-family="{FONT}" '
        f'font-size="{size}" font-weight="{weight}" fill="{color}" {a}>{esc(s)}</text>'
    )


def rect(x, y, w, h, fill, stroke, rx=12, sw=2, opacity=1.0):
    return (
        f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="{rx}" '
        f'fill="{fill}" stroke="{stroke}" stroke-width="{sw}" opacity="{opacity}"/>'
    )


def arrow(x1, y1, x2, y2, color="#64748B", sw=2):
    return (
        f'<line x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}" stroke="{color}" '
        f'stroke-width="{sw}" marker-end="url(#arrow)"/>'
    )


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
        text(1020, 70, f"{n + 1} / 5", 18, "#94A3B8", "bold", "end"),
        icon_badge(60, 142, color, SLIDE_ICONS[n]),
        text(120, 170, SLIDE_TITLES[n], 31, color, "bold", "start"),
    ]
    return "\n".join(out) + "\n" + body + "\n" + footer(n, color)


def footer(n, color):
    out = []
    for i in range(5):
        x = 60 + i * 196
        fill = color if i == n else "#E2E8F0"
        out.append(f'<rect x="{x}" y="1308" width="176" height="8" rx="4" fill="{fill}"/>')
    out.append(text(60, 1290, "NOVA-8 · 8-bit CPU · 16-bit address space", 14, "#94A3B8", "normal", "start"))
    out.append("</svg>")
    return "\n".join(out)


def flags_strip(y, color, highlight):
    """Show all four flags, highlighting the ones relevant to this slide."""
    out = []
    for i, (name, value) in enumerate([("Z", "0"), ("C", "1"), ("S", "1"), ("V", "1")]):
        x = 80 + i * 230
        active = name in highlight
        if active:
            fill = "#DCFCE7" if color == "#047857" else "#EFF6FF"
            stroke = "#16A34A" if color == "#047857" else "#1D4ED8"
            lc = "#166534" if color == "#047857" else "#1E3A8A"
        else:
            fill, stroke, lc = "#FEF3C7", "#B45309", "#78350F"
        out.append(rect(x, y, 200, 60, fill, stroke, rx=14, sw=2))
        out.append(text(x + 100, y + 38, f"{name} = {value}", 22, lc, "bold"))
    return "\n".join(out)


def slide_hook(color, p=1.0):
    body = []
    # Panels fade/slide in
    panel_op = ease(seg(p, 0.0, 0.12))
    left_panel = (
        rect(70, 230, 450, 330, "#EFF6FF", "#1D4ED8", rx=18, sw=2)
        + text(295, 285, "Signed", 28, "#1E3A8A", "bold")
    )
    right_panel = (
        rect(560, 230, 450, 330, "#ECFDF5", "#047857", rx=18, sw=2)
        + text(785, 285, "Unsigned", 28, "#064E3B", "bold")
    )
    body.append(group(left_panel, panel_op, -25 * (1 - panel_op), 0))
    body.append(group(right_panel, panel_op, 25 * (1 - panel_op), 0))

    # Answers appear one after the other
    left_op = ease(seg(p, 0.16, 0.32))
    left_answer = (
        text(295, 380, "127 > −1", 52, "#1D4ED8", "bold")
        + text(295, 455, "JGE / JGT jump", 25, "#1E3A8A", "bold")
        + text(295, 500, "JLT / JLE do not", 20, "#64748B")
    )
    body.append(group(left_answer, left_op, -30 * (1 - left_op), 0))

    right_op = ease(seg(p, 0.34, 0.50))
    right_answer = (
        text(785, 380, "127 < 255", 52, "#047857", "bold")
        + text(785, 455, "JB / JBE jump", 25, "#064E3B", "bold")
        + text(785, 500, "JAE / JA do not", 20, "#64748B")
    )
    body.append(group(right_answer, right_op, 30 * (1 - right_op), 0))

    # Flags label + pills; each pill pops in and then flashes
    label_op = ease(seg(p, 0.54, 0.64))
    body.append(icon("flag", 56, 590, 22, "#475569"))
    body.append(group(text(80, 610, "Same flags:", 22, "#475569", "bold", "start"),
                      label_op, 0, 10 * (1 - label_op)))
    for i, (name, value) in enumerate([("Z", "0"), ("C", "1"), ("S", "1"), ("V", "1")]):
        x = 80 + i * 230
        stem = 0.58 + i * 0.02
        pop = ease(seg(p, stem, stem + 0.10))
        pulse = 0.0
        a = 0.72 + i * 0.035
        if a <= p <= a + 0.12:
            pulse = math.sin(math.pi * (p - a) / 0.12)
        fill = "#FEF3C7"
        stroke = "#B45309"
        lc = "#78350F"
        if pulse > 0:
            fill = "#FEF08A"
            stroke = "#F59E0B"
        pill = rect(x, 630, 200, 60, fill, stroke, rx=14, sw=2)
        if pulse > 0:
            pill += rect(x - 3, 627, 206, 66, "none", "#F59E0B", rx=16, sw=7, opacity=0.55 * pulse)
        pill += text(x + 100, 668, f"{name} = {value}", 22, lc, "bold")
        body.append(group(pill, pop, 0, 12 * (1 - pop)))

    # Takeaway appears after the answers/flags
    why_op = ease(seg(p, 0.80, 0.92))
    why = (
        rect(70, 740, 940, 110, "#FFFBEB", "#F59E0B", rx=16)
        + text(90, 785, "Why? CMP sets the flags; the branch picks the test.", 23, "#78350F", "bold", "start")
        + text(90, 825, "Signed uses S / V. Unsigned uses C. Z handles equality.", 20, "#78350F", "normal", "start")
    )
    body.append(group(why, why_op, 0, 18 * (1 - why_op)))
    next_op = ease(seg(p, 0.86, 0.96))
    body.append(group(text(60, 1020, "Next: how CMP forms all four flags →", 22, "#475569", "normal", "start"),
                      next_op, 0, 10 * (1 - next_op)))
    return header(0, color, "\n".join(body))

def slide1(color, p=1.0):
    body = []
    ex = text(60, 222, "A = 127 (0x7F)   B = 255 (0xFF) = −1 signed = 255 unsigned", 19, "#475569", "normal", "start")
    op = ease(seg(p, 0.0, 0.15))
    body.append(group(ex, op, 0, 10 * (1 - op)))

    diagram = "\n".join([
        rect(80, 255, 190, 115, "#FEF3C7", "#B45309", rx=14),
        text(175, 305, "A", 30, "#78350F", "bold"),
        text(175, 340, "0x7F", 21, "#78350F"),
        rect(290, 255, 190, 115, "#FEF3C7", "#B45309", rx=14),
        text(385, 305, "B", 30, "#78350F", "bold"),
        text(385, 340, "0xFF", 21, "#78350F"),
        rect(520, 255, 250, 115, "#FFE4E6", "#BE123C", rx=14),
        icon("calculator", 540, 268, 24, "#881337"),
        text(645, 305, "ALU", 28, "#881337", "bold"),
        text(645, 340, "A − B", 21, "#881337"),
        rect(810, 255, 190, 115, "#FEF3C7", "#B45309", rx=14),
        icon("flag", 828, 268, 24, "#78350F"),
        text(905, 305, "Flags", 24, "#78350F", "bold"),
        text(905, 340, "Z C S V", 20, "#78350F", "bold"),
        arrow(270, 312, 520, 312),
        arrow(480, 312, 520, 312),
        arrow(770, 312, 810, 312),
    ])
    op = ease(seg(p, 0.08, 0.28))
    body.append(group(diagram, op, 0, 18 * (1 - op)))

    for i, (label, x) in enumerate([("Z = 0", 80), ("C = 1", 310), ("S = 1", 540), ("V = 1", 770)]):
        pop = ease(seg(p, 0.30 + i * 0.04, 0.40 + i * 0.04))
        pill = (
            rect(x, 420, 200, 82, "#FFFBEB", "#B45309", rx=16)
            + text(x + 100, 472, label, 27, "#78350F", "bold")
        )
        body.append(group(pill, pop, 0, 12 * (1 - pop)))

    defs = (
        text(60, 565, "Z = Zero (result is zero)   ·   C = Carry/Borrow (A < B unsigned)", 19, "#78350F", "normal", "start")
        + text(60, 607, "S = Sign (sign bit)   ·   V = Overflow (signed overflow)", 19, "#78350F", "normal", "start")
    )
    op = ease(seg(p, 0.55, 0.70))
    body.append(group(defs, op, 0, 12 * (1 - op)))

    take = (
        rect(80, 670, 920, 100, "#FFFBEB", "#F59E0B", rx=16)
        + text(100, 708, "The difference 0x80 is not stored.", 22, "#78350F", "bold", "start")
        + text(100, 744, "Only the flags matter for the branch.", 19, "#78350F", "normal", "start")
    )
    op = ease(seg(p, 0.75, 0.90))
    body.append(group(take, op, 0, 18 * (1 - op)))
    return header(1, color, "\n".join(body))

def branch_table(n, color, rows, example, conclusion, flags_highlight, p=1.0):
    body = []
    op = ease(seg(p, 0.0, 0.15))
    body.append(group(text(60, 222, example, 24, color, "bold", "start"), op, 0, 10 * (1 - op)))
    op = ease(seg(p, 0.08, 0.22))
    body.append(group(flags_strip(255, color, flags_highlight), op, 0, 12 * (1 - op)))
    y = 345
    for i, (op_code, full, cond, state) in enumerate(rows):
        taken = state == "taken"
        fill = "#DCFCE7" if taken else "#F1F5F9"
        stroke = "#16A34A" if taken else "#CBD5E1"
        lc = "#166534" if taken else "#64748B"
        row = (
            rect(80, y, 920, 88, fill, stroke, rx=12)
            + text(104, y + 32, f"{op_code} · {full}", 19, lc, "bold", "start")
            + text(104, y + 63, f"if {cond}", 19, lc, "normal", "start")
            + text(976, y + 55, state, 18, lc, "bold", "end")
        )
        op = ease(seg(p, 0.25 + i * 0.08, 0.39 + i * 0.08))
        body.append(group(row, op, 0, 14 * (1 - op)))
        y += 106
    conclusion_strip = (
        rect(80, 780, 920, 120, "#DCFCE7", "#16A34A", rx=16)
        + text(100, 825, conclusion[0], 23, "#166534", "bold", "start")
        + text(100, 865, conclusion[1], 20, "#166534", "normal", "start")
    )
    op = ease(seg(p, 0.65, 0.80))
    body.append(group(conclusion_strip, op, 0, 16 * (1 - op)))
    return header(n, color, "\n".join(body))

def slide2(color, p=1.0):
    rows = [
        ("JLT", "Jump if Less Than (signed)", "S ≠ V", "not taken"),
        ("JGE", "Jump if Greater than or Equal (signed)", "S = V", "taken"),
        ("JGT", "Jump if Greater Than (signed)", "Z = 0 and S = V", "taken"),
        ("JLE", "Jump if Less than or Equal (signed)", "Z = 1 or S ≠ V", "not taken"),
    ]
    return branch_table(
        2, color, rows,
        "A = 127, B = −1  →  127 > −1",
        ("S = 1, V = 1  →  S = V",
         "JGE and JGT jump; JLT and JLE do not."),
        {"S", "V"},
        p,
    )


def slide3(color, p=1.0):
    rows = [
        ("JB", "Jump if Below (unsigned)", "C = 1", "taken"),
        ("JAE", "Jump if Above or Equal (unsigned)", "C = 0", "not taken"),
        ("JA", "Jump if Above (unsigned)", "C = 0 and Z = 0", "not taken"),
        ("JBE", "Jump if Below or Equal (unsigned)", "C = 1 or Z = 1", "taken"),
    ]
    return branch_table(
        3, color, rows,
        "A = 127, B = 255  →  127 < 255",
        ("C = 1  →  127 < 255",
         "JB and JBE jump; JAE and JA do not."),
        {"C"},
        p,
    )


def slide4(color, p=1.0):
    body = []
    op = ease(seg(p, 0.0, 0.15))
    body.append(group(text(60, 295, "If the condition is true, PC = the 16-bit target.", 22, "#475569", "normal", "start"), op, 0, 10 * (1 - op)))
    op = ease(seg(p, 0.08, 0.22))
    body.append(group(flags_strip(200, color, set()), op, 0, 12 * (1 - op)))
    flow = "\n".join([
        rect(80, 320, 280, 100, "#EEF2FF", "#818CF8", rx=14),
        text(220, 365, "Fetch branch", 24, "#312E81", "bold"),
        text(220, 397, "3 bytes", 18, "#312E81"),
        rect(400, 320, 280, 100, "#EEF2FF", "#818CF8", rx=14),
        text(540, 365, "Read target", 24, "#312E81", "bold"),
        text(540, 397, "low / high", 18, "#312E81"),
        rect(720, 320, 280, 100, "#FFFFFF", "#4338CA", rx=14),
        text(860, 365, "Condition", 24, "#312E81", "bold"),
        text(860, 397, "true?", 20, "#312E81"),
        arrow(360, 370, 400, 370),
        arrow(680, 370, 720, 370),
    ])
    op = ease(seg(p, 0.25, 0.45))
    body.append(group(flow, op, 0, 18 * (1 - op)))
    truefalse = "\n".join([
        rect(80, 480, 450, 110, "#DCFCE7", "#16A34A", rx=14),
        text(305, 525, "True → PCL = TR, PCH = MDR", 21, "#166534", "bold"),
        text(305, 560, "PC = target", 21, "#166534"),
        rect(570, 480, 430, 110, "#FEE2E2", "#DC2626", rx=14),
        text(785, 525, "False → PC unchanged", 21, "#991B1B", "bold"),
        text(785, 560, "continues after branch", 19, "#991B1B"),
    ])
    op = ease(seg(p, 0.50, 0.65))
    body.append(group(truefalse, op, 0, 16 * (1 - op)))
    take = (
        rect(80, 640, 920, 115, "#FFFBEB", "#F59E0B", rx=16)
        + text(100, 682, "Signed uses S / V.  Unsigned uses C.", 25, "#78350F", "bold", "start")
        + text(100, 722, "Z handles equality in both.", 20, "#78350F", "normal", "start")
    )
    op = ease(seg(p, 0.70, 0.85))
    body.append(group(take, op, 0, 16 * (1 - op)))
    op = ease(seg(p, 0.82, 0.95))
    body.append(group(text(60, 820, "CMP sets the flags once; each branch tests its own condition.", 20, "#475569", "normal", "start"), op, 0, 10 * (1 - op)))
    return header(4, color, "\n".join(body))

def render_slide(n, progress=1.0, bar_progress=None):
    color = SLIDE_COLORS[n]
    if n == 0:
        svg = slide_hook(color, progress)
    elif n == 1:
        svg = slide1(color, progress)
    elif n == 2:
        svg = slide2(color, progress)
    elif n == 3:
        svg = slide3(color, progress)
    else:
        svg = slide4(color, progress)
    if bar_progress is None:
        bar_progress = progress
    seg_x = 60 + n * 196
    fill_w = max(0.0, min(176.0, 176.0 * bar_progress))
    old = f'<rect x="{seg_x}" y="1308" width="176" height="8" rx="4" fill="{color}"/>'
    new = (
        f'<rect x="{seg_x}" y="1308" width="176" height="8" rx="4" fill="#E2E8F0"/>'
        f'<rect x="{seg_x}" y="1308" width="{fill_w:.2f}" height="8" rx="4" fill="{color}"/>'
    )
    return svg.replace(old, new)

def main():
    for pattern in ("frame_*.svg", "frame_*.png"):
        for directory in (SVG_DIR, PNG_DIR):
            for old in directory.glob(pattern):
                old.unlink()
    at = 0
    for n in range(5):
        for i in range(int(FPS * SLIDE_SECONDS)):
            local = i / FPS
            p = min(1.0, local / ANIM_SECONDS)
            bar = min(1.0, local / SLIDE_SECONDS)
            svg = render_slide(n, p, bar)
            (SVG_DIR / f"frame_{at:04d}.svg").write_text(svg)
            subprocess.run(["rsvg-convert", "-w", str(W), str(SVG_DIR / f"frame_{at:04d}.svg"),
                            "-o", str(PNG_DIR / f"frame_{at:04d}.png")], check=True)
            at += 1
    for n in range(5):
        svg = render_slide(n, 1.0)
        (SVG_DIR / f"slide{n+1}.svg").write_text(svg)
        subprocess.run(["rsvg-convert", "-w", str(W), str(SVG_DIR / f"slide{n+1}.svg"),
                        "-o", str(PNG_DIR / f"slide{n+1}.png")], check=True)
    print(f"rendered {at} frames and 5 slides")


if __name__ == "__main__":
    main()
