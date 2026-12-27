#!/usr/bin/env python3
"""Cinematic 4:5 NOVA-8 interrupt film, 1080x1350, 30 fps, 18 seconds."""
from __future__ import annotations

import math
import subprocess
from pathlib import Path

W, H = 1080, 1350
FPS = 30
DURATION = 18.0
FRAMES = int(FPS * DURATION)

OUT = Path("/tmp/nova8-interrupt-film")
SVG_DIR = OUT / "svg"
PNG_DIR = OUT / "png"
SVG_DIR.mkdir(parents=True, exist_ok=True)
PNG_DIR.mkdir(parents=True, exist_ok=True)

FONT = "Poppins, DejaVu Sans, sans-serif"
BG = "#050814"
PANEL = "#0C1528"
PANEL2 = "#111C33"
BORDER = "#263654"
TEXT = "#F8FAFC"
MUTED = "#94A3B8"
PURPLE = "#A78BFA"
PURPLE2 = "#7C3AED"
TEAL = "#2DD4BF"
TEAL2 = "#0D9488"
AMBER = "#FBBF24"
RED = "#FB7185"
BLUE = "#60A5FA"
GREEN = "#34D399"


def esc(s):
    return s.replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;")


def clamp(x):
    return max(0.0, min(1.0, x))


def smooth(a, b, t):
    if b <= a:
        return 1.0 if t >= b else 0.0
    x = clamp((t - a) / (b - a))
    return x * x * (3 - 2 * x)


def ease_out(x):
    x = clamp(x)
    return 1.0 - (1.0 - x) ** 3


def text(x, y, s, size=22, color=TEXT, weight=500, anchor="middle", **attrs):
    a = " ".join(f'{k.replace("_", "-")}="{v}"' for k, v in attrs.items())
    return (
        f'<text x="{x}" y="{y}" text-anchor="{anchor}" font-family="{FONT}" '
        f'font-size="{size}" font-weight="{weight}" fill="{color}" {a}>{esc(s)}</text>'
    )


def rect(x, y, w, h, fill, stroke="none", rx=16, sw=2, opacity=1.0):
    return (
        f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="{rx}" fill="{fill}" '
        f'stroke="{stroke}" stroke-width="{sw}" opacity="{opacity}"/>'
    )


def line(x1, y1, x2, y2, color=MUTED, sw=2, dash=None, opacity=1.0):
    d = f' stroke-dasharray="{dash}"' if dash else ""
    return (
        f'<line x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}" stroke="{color}" '
        f'stroke-width="{sw}"{d} opacity="{opacity}"/>'
    )


def arrow(x1, y1, x2, y2, color=AMBER, sw=3, dash=None):
    d = f' stroke-dasharray="{dash}"' if dash else ""
    return (
        f'<line x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}" stroke="{color}" '
        f'stroke-width="{sw}"{d} marker-end="url(#arrow)"/>'
    )


def group(content, alpha=1.0, scale=1.0, cx=W / 2, cy=H / 2):
    if alpha <= 0.001:
        return ""
    return (
        f'<g opacity="{alpha:.3f}" transform="translate({cx} {cy}) scale({scale:.4f}) '
        f'translate({-cx} {-cy})">{content}</g>'
    )


def panel(x, y, w, h, active=False, color=PURPLE2, title=None):
    out = [
        rect(x + 2, y + 7, w, h, "#000000", "none", rx=20, opacity=0.35),
        rect(x, y, w, h, PANEL, BORDER, rx=18, sw=2),
    ]
    if active:
        out.append(rect(x - 2, y - 2, w + 4, h + 4, "none", color, rx=20, sw=7, opacity=0.22))
        out.append(rect(x, y, w, h, "none", color, rx=18, sw=3))
    if title:
        out.append(text(x + 22, y + 34, title, 18, color, 700, "start", letter_spacing="1"))
    return "".join(out)


def cpu(x, y, w, h, active=False):
    out = []
    pin = 9
    for i in range(4):
        yy = y + h * (0.2 + i * 0.2)
        out.append(rect(x - pin, yy, pin, 7, "#3B2A6E", PURPLE2, rx=2, sw=1))
        out.append(rect(x + w, yy, pin, 7, "#3B2A6E", PURPLE2, rx=2, sw=1))
    for i in range(4):
        xx = x + w * (0.2 + i * 0.2)
        out.append(rect(xx, y - pin, 7, pin, "#3B2A6E", PURPLE2, rx=2, sw=1))
        out.append(rect(xx, y + h, 7, pin, "#3B2A6E", PURPLE2, rx=2, sw=1))
    out.append(panel(x, y, w, h, active, PURPLE, None))
    out.append(rect(x + w * 0.22, y + h * 0.22, w * 0.56, h * 0.56, "#1B123F", PURPLE, rx=12, sw=2))
    out.append(text(x + w / 2, y + h / 2 + 8, "CPU", 26, PURPLE, 700))
    return "".join(out)


def timer(x, y, w, h, active=False, t=0.0):
    out = [panel(x, y, w, h, active, AMBER, "TIMER")]
    cx, cy = x + w * 0.5, y + h * 0.57
    out.append(rect(x + 22, y + 48, w - 44, h - 72, "#1A1720", "#4A3A19", rx=14, sw=2))
    out.append(f'<circle cx="{cx}" cy="{cy}" r="40" fill="#2A2214" stroke="{AMBER}" stroke-width="3"/>')
    out.append(f'<circle cx="{cx}" cy="{cy}" r="29" fill="none" stroke="#6B5A30" stroke-width="2"/>')
    out.append(line(cx, cy, cx, cy - 24, AMBER, 3))
    out.append(line(cx, cy, cx + 20, cy + 12, AMBER, 3))
    if active:
        p = 0.5 + 0.5 * math.sin(t * 8)
        out.append(f'<circle cx="{cx}" cy="{cy}" r="{48 + 10 * p:.1f}" fill="none" stroke="{AMBER}" '
                   f'stroke-width="3" opacity="{0.5 * (1 - p):.3f}"/>')
    out.append(text(x + w / 2, y + h - 16, "IRQ0", 24, AMBER, 700))
    return "".join(out)


def controller_panel(x, y, w, h, active=False, reveal=1.0, compact=False):
    out = [panel(x, y, w, h, active, PURPLE, "IRQ CONTROLLER")]
    chips = [("IRR 1", "#3A1620", RED, "#FDBA74"), ("IMR 0", "#33270E", AMBER, "#FDE68A"), ("ISR 0", "#0D2E27", GREEN, "#86EFAC")]
    for i, (label, fill, stroke, fg) in enumerate(chips):
        row_y = y + 66 + i * 62
        op = clamp(reveal * 3 - i * 0.35)
        out.append(rect(x + 26, row_y, w - 52, 46, fill, stroke, rx=10, sw=2, opacity=op))
        out.append(text(x + 46, row_y + 30, label, 21 if compact else 23, fg, 700, "start", opacity=op))
    if not compact:
        out.append(text(x + w / 2, y + h - 24, "lowest bit wins", 16, MUTED, 500))
    return "".join(out)


def stack_panel(x, y, w, h, active=False, reveal=1.0):
    out = [panel(x, y, w, h, active, BLUE, "STACK")]
    out.append(text(x + 24, y + 78, "SP", 16, MUTED, 500, "start"))
    out.append(text(x + 70, y + 78, "0xDFFF", 20, BLUE, 700, "start"))
    rows = [("0xDFFE", "PCH 08"), ("0xDFFD", "PCL 23")]
    for i, (addr, value) in enumerate(rows):
        op = clamp(reveal * 3.5 - i * 0.7)
        yy = y + 106 + i * 64
        out.append(rect(x + 24, yy, w - 48, 52, "#101B33", "#36558A", rx=10, sw=2, opacity=op))
        out.append(text(x + 40, yy + 34, addr, 19, "#93C5FD", 600, "start", opacity=op))
        out.append(text(x + 175, yy + 34, value, 21, BLUE, 700, "start", opacity=op))
    out.append(text(x + 24, y + h - 30, "PC saved as two bytes", 16, MUTED, 500, "start"))
    return "".join(out)


def vector_panel(x, y, w, h, active=False, reveal=1.0):
    out = [panel(x, y, w, h, active, GREEN, "VECTOR TABLE")]
    out.append(text(x + 24, y + 76, "0x0800", 17, "#86EFAC", 600, "start"))
    out.append(text(x + 132, y + 76, "0x51", 21, GREEN, 700, "start"))
    out.append(text(x + 24, y + 120, "0x0801", 17, "#86EFAC", 600, "start"))
    out.append(text(x + 132, y + 120, "0x08", 21, GREEN, 700, "start"))
    op = clamp(reveal)
    out.append(rect(x + 24, y + 158, w - 48, 72, "#0B2A23", "#1D6B5B", rx=12, sw=2, opacity=op))
    out.append(text(x + w / 2, y + 188, "PC = 0x0851", 28, GREEN, 700, opacity=op))
    out.append(text(x + w / 2, y + 216, "handler entry", 16, "#86EFAC", 500, opacity=op))
    return "".join(out)


def handler_panel(x, y, w, h, active=False, reveal=1.0):
    out = [panel(x, y, w, h, active, TEAL, "HANDLER")]
    out.append(text(x + 26, y + 82, "Handler at 0x0851", 25, TEAL, 700, "start"))
    out.append(text(x + 26, y + 126, "save A/B/C + flags", 20, "#99F6E4", 500, "start", opacity=clamp(reveal * 2)))
    out.append(text(x + 26, y + 166, "run code — finish with RET", 20, "#99F6E4", 500, "start", opacity=clamp(reveal * 2 - 0.3)))
    return "".join(out)


def packet(cx, cy, color=AMBER):
    return (
        f'<circle cx="{cx:.1f}" cy="{cy:.1f}" r="34" fill="{color}" opacity="0.12"/>'
        f'<circle cx="{cx:.1f}" cy="{cy:.1f}" r="16" fill="{color}" opacity="0.3"/>'
        f'<circle cx="{cx:.1f}" cy="{cy:.1f}" r="7" fill="#FFFFFF" stroke="{color}" stroke-width="2"/>'
    )


def path_point(points, p):
    p = clamp(p)
    segs = []
    total = 0.0
    for a, b in zip(points, points[1:]):
        d = math.dist(a, b)
        segs.append(d)
        total += d
    if total == 0:
        return points[0]
    target = total * p
    for (a, b), d in zip(zip(points, points[1:]), segs):
        if target <= d or d == 0:
            q = 0 if d == 0 else target / d
            return a[0] + (b[0] - a[0]) * q, a[1] + (b[1] - a[1]) * q
        target -= d
    return points[-1]


def background(t):
    return "".join([
        f'<rect width="{W}" height="{H}" fill="{BG}"/>',
        f'<rect width="{W}" height="{H}" fill="url(#glow)"/>',
        f'<rect width="{W}" height="{H}" fill="url(#grid)" opacity="0.55"/>',
    ])


def brand():
    return "".join([
        rect(54, 38, 8, 56, TEAL, "none", rx=4, sw=1),
        text(76, 63, "NOVA-8", 22, TEXT, 700, "start"),
        text(76, 86, "interrupts", 13, MUTED, 500, "start"),
        text(1026, 63, "A CONTROLLED DETOUR", 14, MUTED, 600, "end", letter_spacing="2"),
    ])


def progress(t):
    p = clamp(t / DURATION)
    return "".join([
        rect(54, 1307, 972, 4, "#1A253C", "none", rx=2, sw=1),
        rect(54, 1307, 972 * p, 4, AMBER, "none", rx=2, sw=1),
    ])


def scene1(t):
    out = []
    title_op = ease_out(smooth(0.0, 0.6, t))
    out.append(f'<g opacity="{title_op:.3f}">')
    out.append(text(540, 210, "A timer fires.", 68, TEXT, 700))
    out.append("</g>")
    out.append(text(540, 270, "The CPU is in the middle of an instruction.", 25, MUTED, 500, opacity=ease_out(smooth(0.35, 1.1, t))))

    # main execution track
    out.append(text(54, 355, "MAIN PROGRAM", 17, MUTED, 600, "start", letter_spacing="1"))
    cards = [("0x0820", 54), ("0x0823", 300), ("0x0826", 546), ("0x0829", 792)]
    for i, (addr, x) in enumerate(cards):
        op = ease_out(smooth(0.4 + i * 0.1, 0.8 + i * 0.1, t))
        current = addr == "0x0823"
        active = current and t > 1.0
        out.append(rect(x, 385, 198, 96, PANEL2, AMBER if active else BORDER, rx=14, sw=3 if active else 2, opacity=op))
        out.append(text(x + 99, 443, addr, 24, AMBER if active else TEXT, 600, opacity=op))
        if current:
            out.append(rect(x + 78, 361, 42, 10, AMBER, "none", rx=5, sw=1, opacity=clamp(t * 2) * 0.9))
            out.append(text(x + 99, 508, "current", 15, AMBER, 600, opacity=clamp((t - 1.0) * 2)))

    timer_op = ease_out(smooth(1.3, 2.0, t))
    out.append(f'<g opacity="{timer_op:.3f}">')
    out.append(timer(54, 625, 188, 176, active=t > 1.7, t=t))
    out.append(controller_panel(292, 642, 224, 198, active=t > 2.0, reveal=clamp((t - 1.8) * 2.0), compact=True))
    out.append(arrow(244, 722, 292, 722, AMBER, 3))
    out.append(text(268, 706, "IRQ0", 15, AMBER, 600))
    out.append(arrow(516, 726, 588, 726, AMBER, 3))
    out.append("</g>")

    cpu_op = ease_out(smooth(1.9, 2.6, t))
    out.append(f'<g opacity="{cpu_op:.3f}">')
    out.append(cpu(590, 604, 330, 270, active=t > 2.2))
    out.append(text(755, 806, "PC 0x0823", 22, AMBER, 600))
    bar_w = 210
    bar_p = smooth(2.5, 4.2, t)
    out.append(rect(650, 826, bar_w, 8, "#1D2B46", "none", rx=4, sw=1))
    out.append(rect(650, 826, bar_w * bar_p, 8, AMBER, "none", rx=4, sw=1))
    out.append(text(755, 856, "finish instruction", 16, MUTED, 500))
    if t > 4.0:
        out.append(text(755, 900, "✓ finished", 20, GREEN, 700, opacity=ease_out(smooth(4.0, 4.3, t))))
    out.append("</g>")

    # moving IRQ pulse across the wire
    if 1.8 < t < 4.6:
        p = clamp((t - 1.8) / 2.2)
        if p < 0.5:
            x = 268 + (516 - 268) * (p * 2)
            y = 724
        else:
            x = 516 + (590 - 516) * ((p - 0.5) * 2)
            y = 726
        out.append(packet(x, y, AMBER))

    caption = "One rule: finish the current instruction first."
    op = ease_out(smooth(2.8, 3.4, t))
    out.append(text(540, 1005, caption, 30, TEXT, 600, opacity=op))
    out.append(text(540, 1050, "Then the CPU takes the detour.", 22, MUTED, 500, opacity=ease_out(smooth(4.1, 4.5, t))))
    return "".join(out)


def scene2(t):
    out = []
    title_op = ease_out(smooth(0.0, 0.6, t))
    out.append(text(540, 165, "The detour", 58, TEXT, 700, opacity=title_op))
    out.append(text(540, 218, "IRQ0 → save PC → vector → handler", 22, MUTED, 500, opacity=ease_out(smooth(0.2, 0.8, t))))

    # panels fade in; each brightens in sequence
    c_active = 0.1 < t < 2.0
    s_active = 1.2 < t < 3.4
    v_active = 2.7 < t < 4.7
    h_active = 4.0 < t < 5.8
    c_op = ease_out(smooth(0.0, 0.4, t))
    s_op = ease_out(smooth(0.7, 1.1, t))
    v_op = ease_out(smooth(1.0, 1.4, t))
    h_op = ease_out(smooth(1.3, 1.7, t))

    out.append(f'<g opacity="{c_op:.3f}">')
    out.append(controller_panel(54, 280, 430, 255, active=c_active, reveal=clamp((t - 0.1) * 3)))
    out.append("</g>")
    out.append(f'<g opacity="{s_op:.3f}">')
    out.append(stack_panel(54, 590, 430, 305, active=s_active, reveal=clamp((t - 1.0) * 3)))
    out.append("</g>")
    out.append(f'<g opacity="{v_op:.3f}">')
    out.append(vector_panel(570, 590, 450, 305, active=v_active, reveal=clamp((t - 2.2) * 2.5)))
    out.append("</g>")
    out.append(f'<g opacity="{h_op:.3f}">')
    out.append(handler_panel(300, 950, 480, 205, active=h_active, reveal=clamp((t - 3.7) * 2)))
    out.append("</g>")

    # path connectors
    out.append(arrow(268, 535, 268, 590, PURPLE, 3))
    out.append(arrow(484, 742, 570, 742, BLUE, 3))
    out.append(arrow(795, 895, 620, 950, GREEN, 3))

    # moving packet along the detour
    points = [(268, 400), (268, 740), (795, 742), (540, 1040)]
    if t > 0.2:
        p = clamp((t - 0.2) / 5.4)
        px, py = path_point(points, p)
        out.append(packet(px, py, AMBER))
    out.append(text(540, 1228, "One detour. Four handoffs.", 22, MUTED, 500, opacity=ease_out(smooth(4.6, 5.1, t))))
    return "".join(out)


def scene3(t):
    out = []
    total = 4.8
    out.append(text(540, 165, "The handoff", 58, TEXT, 700, opacity=ease_out(smooth(0.0, 0.5, t))))
    out.append(text(540, 218, "Hardware saves the PC. The handler saves the rest.", 22, MUTED, 500, opacity=ease_out(smooth(0.2, 0.8, t))))

    # hardware panel
    out.append(panel(54, 280, 450, 330, active=t < 1.5, color=PURPLE, title="HARDWARE"))
    out.append(text(80, 380, "saves PC only", 28, PURPLE, 700, "start"))
    out.append(text(80, 420, "PCH 0x08 at 0xDFFE", 19, "#C4B5FD", 500, "start"))
    out.append(text(80, 454, "PCL 0x23 at 0xDFFD", 19, "#C4B5FD", 500, "start"))
    out.append(text(80, 500, "SP = 0xDFFD", 20, PURPLE, 600, "start"))

    # handler panel
    out.append(panel(576, 280, 450, 330, active=t >= 0.8, color=TEAL, title="HANDLER"))
    out.append(text(602, 380, "must save A / B / C", 26, TEAL, 700, "start"))
    out.append(text(602, 420, "+ flags it modifies", 26, TEAL, 700, "start"))
    for i, label in enumerate(["A", "B", "C"]):
        out.append(rect(602 + i * 62, 466, 52, 44, "#0D2E2A", TEAL2, rx=9, sw=2))
        out.append(text(628 + i * 62, 496, label, 20, "#99F6E4", 700))
    out.append(rect(790, 466, 170, 44, "#2A2214", AMBER, rx=9, sw=2))
    out.append(text(875, 496, "Z C S V", 20, "#FDE68A", 700))

    # handoff arrow
    out.append(arrow(510, 450, 570, 450, AMBER, 3))
    out.append(text(540, 432, "handoff", 14, AMBER, 600))

    # RET / resume
    ret_op = ease_out(smooth(1.8, 2.4, t))
    out.append(f'<g opacity="{ret_op:.3f}">')
    out.append(panel(54, 670, 972, 230, active=t > 2.2, color=AMBER, title="RET"))
    out.append(text(82, 762, "RET pops PCL 0x23, then PCH 0x08.", 23, "#FDE68A", 600, "start"))
    out.append(text(82, 802, "SP = 0xDFFF  ·  PC = 0x0823  ·  main resumes", 22, AMBER, 700, "start"))
    out.append(arrow(650, 760, 760, 760, AMBER, 3))
    out.append(text(870, 790, "back to main", 20, MUTED, 500))
    out.append("</g>")

    # end pull-away
    return "".join(out)


def endcard(t):
    out = []
    op1 = ease_out(smooth(0.0, 0.35, t))
    op2 = ease_out(smooth(0.35, 0.75, t))
    out.append(f'<g opacity="{op1:.3f}">')
    out.append(text(540, 520, "NOT A RESTART.", 42, MUTED, 600))
    out.append("</g>")
    out.append(f'<g opacity="{op2:.3f}">')
    out.append(text(540, 620, "A CONTROLLED DETOUR.", 58, TEXT, 700))
    out.append(text(540, 690, "finish  →  save PC  →  vector  →  handler  →  RET", 23, MUTED, 500))
    out.append("</g>")
    out.append(rect(392, 790, 296, 12, AMBER, "none", rx=6, sw=1, opacity=clamp((t - 0.6) * 2) * 0.8))
    out.append(text(540, 840, "NOVA-8 · interrupts", 20, AMBER, 600, opacity=clamp((t - 0.7) * 2)))
    return "".join(out)


def render_at(t):
    out = [
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}" viewBox="0 0 {W} {H}">',
        '<defs>',
        '<radialGradient id="glow" cx="0.5" cy="0.30" r="0.8">'
        '<stop offset="0" stop-color="#182B5E" stop-opacity="0.95"/>'
        '<stop offset="0.55" stop-color="#0A1329" stop-opacity="0.65"/>'
        '<stop offset="1" stop-color="#050814" stop-opacity="0"/>'
        '</radialGradient>',
        '<pattern id="grid" width="54" height="54" patternUnits="userSpaceOnUse">'
        '<path d="M54 0H0V54" fill="none" stroke="#2A3B60" stroke-width="1" opacity="0.35"/></pattern>',
        '<marker id="arrow" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse">'
        '<path d="M 0 0 L 10 5 L 0 10 z" fill="#FBBF24"/></marker>',
        '</defs>',
        background(t),
        brand(),
    ]
    a1 = 1 - smooth(4.9, 5.2, t)
    a2 = smooth(4.9, 5.2, t) * (1 - smooth(11.3, 11.6, t))
    a3 = smooth(11.3, 11.6, t) * (1 - smooth(16.2, 16.5, t))
    a4 = smooth(16.2, 16.5, t)
    if a1 > 0:
        s1 = 1 + 0.03 * smooth(0, 5.2, t)
        out.append(group(scene1(t), a1, s1, 540, 620))
    if a2 > 0:
        s2 = 1 + 0.04 * smooth(0, 6.4, max(0, t - 5.2))
        out.append(group(scene2(max(0, t - 5.2)), a2, s2, 540, 620))
    if a3 > 0:
        s3 = 1 + 0.03 * smooth(0, 4.8, max(0, t - 11.6))
        out.append(group(scene3(max(0, t - 11.6)), a3, s3, 540, 620))
    if a4 > 0:
        out.append(group(endcard(max(0, t - 16.4)), a4, 1.0, 540, 620))
    out.append(progress(t))
    out.append("</svg>")
    return "\n".join(out)


def main():
    for pattern in ("frame_*.svg", "frame_*.png"):
        for directory in (SVG_DIR, PNG_DIR):
            for old in directory.glob(pattern):
                old.unlink()
    for i in range(FRAMES):
        svg = render_at(i / FPS)
        (SVG_DIR / f"frame_{i:04d}.svg").write_text(svg)
        subprocess.run(["rsvg-convert", "-w", str(W), str(SVG_DIR / f"frame_{i:04d}.svg"),
                        "-o", str(PNG_DIR / f"frame_{i:04d}.png")], check=True)
    (SVG_DIR / "poster.svg").write_text(render_at(10.2))
    subprocess.run(["rsvg-convert", "-w", str(W), str(SVG_DIR / "poster.svg"),
                    "-o", str(OUT / "poster.png")], check=True)
    print(f"rendered {FRAMES} frames + poster")


if __name__ == "__main__":
    main()
