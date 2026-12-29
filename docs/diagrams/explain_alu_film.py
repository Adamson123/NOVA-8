#!/usr/bin/env python3
"""NOVA-8 ALU film: signed/unsigned multiply and divide, 1080x1350, 30 fps, 24 s."""
from __future__ import annotations

import subprocess
from pathlib import Path

W, H = 1080, 1350
FPS = 30
DURATION = 24.0
FRAMES = int(FPS * DURATION)

OUT = Path("/tmp/nova8-alu-film")
SVG_DIR = OUT / "svg"
PNG_DIR = OUT / "png"
SVG_DIR.mkdir(parents=True, exist_ok=True)
PNG_DIR.mkdir(parents=True, exist_ok=True)

FONT = "Poppins, DejaVu Sans, sans-serif"
BG = "#050814"
PANEL = "#0C1528"
TEXT = "#F8FAFC"
MUTED = "#94A3B8"
BORDER = "#263654"
PURPLE = "#A78BFA"
AMBER = "#FBBF24"
BLUE = "#60A5FA"
TEAL = "#2DD4BF"
GREEN = "#34D399"
RED = "#FB7185"

LANE_L = 54
LANE_R = 552
LANE_W = 474
LANE_Y = 415
LANE_H = 470
SNAP_Y = 235
SNAP_H = 135


def esc(s):
    return str(s).replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;")


def clamp(x):
    return max(0.0, min(1.0, x))


def smooth(a, b, t):
    if b <= a:
        return 1.0 if t >= b else 0.0
    x = clamp((t - a) / (b - a))
    return x * x * (3 - 2 * x)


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


def translate_group(content, dy=0.0, alpha=1.0):
    if alpha <= 0.001:
        return ""
    return f'<g opacity="{alpha:.3f}" transform="translate(0 {dy:.1f})">{content}</g>'


def panel(x, y, w, h, active=False, color=PURPLE, title=None):
    out = [
        rect(x + 2, y + 7, w, h, "#000000", "none", rx=20, opacity=0.35),
        rect(x, y, w, h, PANEL, BORDER, rx=18, sw=2),
    ]
    if active:
        out.append(rect(x - 2, y - 2, w + 4, h + 4, "none", color, rx=20, sw=7, opacity=0.20))
        out.append(rect(x, y, w, h, "none", color, rx=18, sw=2.5))
    if title:
        out.append(text(x + 22, y + 34, title, 18, color, 700, "start", letter_spacing="1"))
    return "".join(out)


def packet(cx, cy, color=AMBER, r=7):
    return (
        f'<circle cx="{cx:.1f}" cy="{cy:.1f}" r="{r * 4.4:.1f}" fill="{color}" opacity="0.12"/>'
        f'<circle cx="{cx:.1f}" cy="{cy:.1f}" r="{r * 2.1:.1f}" fill="{color}" opacity="0.28"/>'
        f'<circle cx="{cx:.1f}" cy="{cy:.1f}" r="{r}" fill="#FFFFFF" stroke="{color}" stroke-width="2"/>'
    )


def background():
    return "".join([
        f'<rect width="{W}" height="{H}" fill="{BG}"/>',
        f'<rect width="{W}" height="{H}" fill="url(#glow)"/>',
        f'<rect width="{W}" height="{H}" fill="url(#grid)" opacity="0.55"/>',
    ])


def brand():
    return "".join([
        rect(54, 38, 8, 56, TEAL, "none", rx=4, sw=1),
        text(76, 63, "NOVA-8", 22, TEXT, 700, "start"),
        text(76, 86, "ALU", 13, MUTED, 500, "start"),
        text(1026, 63, "SAME BYTES · TWO READS", 14, MUTED, 600, "end", letter_spacing="2"),
    ])


def progress(t):
    p = clamp(t / DURATION)
    return "".join([
        rect(54, 1307, 972, 4, "#1A253C", "none", rx=2, sw=1),
        rect(54, 1307, 972 * p, 4, AMBER, "none", rx=2, sw=1),
    ])


def flag_chip(x, y, w, label, value, color, fs=16, opacity=1.0):
    active = value == 1
    return "".join([
        rect(x, y, w, 72, "#111C33", color if active else "#2B3A57", rx=10, sw=2, opacity=opacity),
        text(x + 14, y + 26, label, fs, MUTED, 700, "start", opacity=opacity),
        text(x + w - 14, y + 54, str(value), 28, color if active else MUTED, 700, "end", opacity=opacity),
    ])


def flag_row(x, y, w, values, opacity=1.0):
    labels = ["Z", "S", "C", "V"]
    colors = [GREEN, AMBER, BLUE, RED]
    gap = 8
    cw = (w - 3 * gap) / 4
    out = []
    for i, (label, value, color) in enumerate(zip(labels, values, colors)):
        out.append(flag_chip(x + i * (cw + gap), y, cw, label, value, color, opacity=opacity))
    return "".join(out)


def bit_strip(x, y, value, color):
    bits = f"{value:08b}"
    cell, gap, height = 64, 8, 82
    out = []
    for i, bit in enumerate(bits):
        bx = x + i * (cell + gap)
        sign = i == 0
        out.append(rect(bx, y, cell, height, "#221B13" if sign else "#111C33",
                        color if sign else "#2B3A57", rx=10, sw=2.5 if sign else 2))
        out.append(text(bx + cell / 2, y + 55, bit, 36, color if sign else TEXT, 700))
    out.append(text(x + cell / 2, y + height + 28, "sign", 15, AMBER, 600))
    out.append(text(x + 8 * cell + 7 * gap - cell / 2, y + height + 28, "LSB", 15, MUTED, 500))
    return "".join(out)


def interpretation_card(x, y, title, value, note, color, opacity=1.0):
    return "".join([
        panel(x, y, 440, 160, active=True, color=color, title=title),
        text(x + 24, y + 96, value, 56, color, 700, "start", opacity=opacity),
        text(x + 24, y + 132, note, 18, MUTED, 500, "start", opacity=opacity),
    ])


def snapshot_panel(x, y, w, h, active=False, reset=0.0):
    out = [panel(x, y, w, h, active=active, color=AMBER, title="INPUT SNAPSHOT")]
    if reset > 0:
        out.append(rect(x + w - 156, y + 14, 134, 30, "#3A2A10", AMBER, rx=8, sw=1.5,
                        opacity=0.9 * reset))
        out.append(text(x + w - 89, y + 35, "FRESH COPY", 12, "#FDE68A", 700,
                        opacity=0.9 * reset))
    bw = (w - 48 - 12) / 2
    for i, (label, value, color) in enumerate([("A", "0x9C", AMBER), ("B", "0x07", BLUE)]):
        bx = x + 24 + i * (bw + 12)
        out.append(rect(bx, y + 50, bw, 66, "#101B33", "#2B3A57", rx=10, sw=2))
        out.append(text(bx + 16, y + 74, label, 14, MUTED, 600, "start"))
        out.append(text(bx + 16, y + 102, value, 25, color, 700, "start"))
    return "".join(out)


def lane_panel(x, y, w, h, title, color, active=True):
    return panel(x, y, w, h, active=active, color=color, title=title)


def lane_arrow(x1, y1, x2, y2, color):
    return arrow(x1, y1, x2, y2, color, 3)


def byte_box(x, y, w, h, label, value, color, opacity=1.0):
    return "".join([
        rect(x, y, w, h, "#101B33", color, rx=12, sw=2.5, opacity=opacity),
        text(x + 16, y + 30, label, 16, MUTED, 600, "start", opacity=opacity),
        text(x + w / 2, y + 70, value, 36, color, 700, opacity=opacity),
    ])


def stage_title(title, subtitle):
    return (
        text(540, 150, title, 50, TEXT, 700)
        + text(540, 199, subtitle, 21, MUTED, 500)
    )


def stage_arrows(t, copy=False):
    out = [
        lane_arrow(291, 370, 291, LANE_Y - 3, BLUE),
        lane_arrow(789, 370, 789, LANE_Y - 3, TEAL),
    ]
    if copy:
        p = smooth(0.2, 1.0, t)
        out.append(packet(291, 370 + 45 * p, BLUE, 6))
        out.append(packet(789, 370 + 45 * p, TEAL, 6))
    return "".join(out)


def lane_copy_body(x, y, color, signed, opacity=1.0):
    ops = ("IMUL", "IDIV") if signed else ("MUL", "DIV")
    out = [
        text(x + 24, y + 110, "A = 0x9C", 28, AMBER, 700, "start", opacity=opacity),
        text(x + 24, y + 168, "B = 0x07", 28, BLUE, 700, "start", opacity=opacity),
        rect(x + 24, y + 220, 170, 44, "#111C33", color, rx=10, sw=1.5, opacity=opacity),
        text(x + 109, y + 249, "fresh copy", 16, color, 600, opacity=opacity),
        text(x + 24, y + 330, "UPCOMING", 14, MUTED, 600, "start", opacity=opacity),
    ]
    for i, op in enumerate(ops):
        bx = x + 24 + i * 154
        out.append(rect(bx, y + 350, 140, 50, "#111C33", color, rx=10, sw=1.5, opacity=opacity))
        out.append(text(bx + 70, y + 382, op, 22, color, 700, opacity=opacity))
    return "".join(out)


def multiply_body(x, y, color, signed, t):
    expr = "-100 × 7 = -700" if signed else "156 × 7 = 1092"
    b_val, a_val = ("0xFD", "0x44") if signed else ("0x04", "0x44")
    flags = [0, 0, 0, 1] if signed else [0, 0, 1, 0]
    note = "V=1: -700 doesn't fit i8" if signed else "C=1: high byte used"
    op_vis = smooth(0.15, 0.55, t)
    result_vis = smooth(0.65, 1.05, t)
    flag_vis = smooth(1.15, 1.55, t)
    note_vis = smooth(1.55, 1.95, t)
    out = [
        text(x + 24, y + 108, expr, 26, TEXT, 600, "start", opacity=op_vis),
    ]
    bw = 196
    out.append(byte_box(x + 22, y + 136, bw, 98, "B", b_val, color, opacity=result_vis))
    out.append(byte_box(x + 22 + bw + 16, y + 136, bw, 98, "A", a_val, AMBER, opacity=result_vis))
    if 0.45 < t < 1.05:
        p = smooth(0.45, 1.05, t)
        out.append(packet(x + 146, y + 122 + 34 * p, color, 5))
        out.append(packet(x + 324, y + 122 + 34 * p, AMBER, 5))
    out.append(flag_row(x + 24, y + 294, 426, flags, opacity=flag_vis))
    out.append(text(x + 24, y + 438, note, 17, MUTED, 500, "start", opacity=note_vis))
    return "".join(out)


def divide_body(x, y, color, signed, t):
    expr = "-100 ÷ 7 = -14 r -2" if signed else "156 ÷ 7 = 22 r 2"
    a_val, b_val = ("0xF2", "0xFE") if signed else ("0x16", "0x02")
    flags = [0, 1, 0, 0] if signed else [0, 0, 0, 0]
    note = "truncates toward zero" if signed else "quotient A · remainder B"
    op_vis = smooth(0.15, 0.55, t)
    result_vis = smooth(0.65, 1.05, t)
    flag_vis = smooth(1.15, 1.55, t)
    note_vis = smooth(1.55, 1.95, t)
    out = [
        text(x + 24, y + 108, expr, 25, TEXT, 600, "start", opacity=op_vis),
    ]
    bw = 196
    out.append(byte_box(x + 22, y + 136, bw, 98, "A", a_val, AMBER, opacity=result_vis))
    out.append(byte_box(x + 22 + bw + 16, y + 136, bw, 98, "B", b_val, color, opacity=result_vis))
    if 0.45 < t < 1.05:
        p = smooth(0.45, 1.05, t)
        out.append(packet(x + 146, y + 122 + 34 * p, AMBER, 5))
        out.append(packet(x + 324, y + 122 + 34 * p, color, 5))
    out.append(flag_row(x + 24, y + 294, 426, flags, opacity=flag_vis))
    out.append(text(x + 24, y + 438, note, 17, MUTED, 500, "start", opacity=note_vis))
    return "".join(out)


def flag_card(x, y, letter, desc, example, color, opacity=1.0):
    return "".join([
        panel(x, y, 460, 230, active=True, color=color),
        text(x + 28, y + 126, letter, 70, color, 700, "start", opacity=opacity),
        text(x + 118, y + 82, desc, 21, TEXT, 600, "start", opacity=opacity),
        text(x + 118, y + 124, example, 17, MUTED, 500, "start", opacity=opacity),
    ])


def scene1(t):
    out = [
        text(540, 190, "Same bits. Different number.", 52, TEXT, 700, opacity=smooth(0, 0.35, t)),
        text(540, 240, "A = 0x9C. The opcode decides how the ALU reads it.", 22, MUTED, 500, opacity=smooth(0.15, 0.5, t)),
        panel(220, 320, 640, 260, active=True, color=AMBER, title="REGISTER A · 0x9C"),
    ]
    out.append(group(bit_strip(256, 366, 0x9C, AMBER), smooth(0.35, 0.9, t)))
    out.append(text(540, 500, "The byte does not change. The interpretation does.", 20, MUTED, 500,
                    opacity=smooth(0.9, 1.3, t)))
    out.append(arrow(310, 588, 300, 650, BLUE, 3))
    out.append(arrow(770, 588, 780, 650, TEAL, 3))
    out.append(translate_group(
        interpretation_card(80, 650, "UNSIGNED", "156", "0x9C → 156", BLUE),
        dy=18 * (1 - smooth(1.4, 1.9, t)), alpha=smooth(1.4, 1.9, t),
    ))
    out.append(translate_group(
        interpretation_card(560, 650, "SIGNED i8", "-100", "0x9C → -100", TEAL),
        dy=18 * (1 - smooth(1.55, 2.05, t)), alpha=smooth(1.55, 2.05, t),
    ))
    out.append(text(540, 980, "Same byte. Two readings. The opcode chooses.", 25, AMBER, 600,
                    opacity=smooth(2.0, 2.5, t)))
    return "".join(out)


def scene2(t):
    out = [
        stage_title("One snapshot. Two paths.",
                    "A = 0x9C · B = 0x07. Each opcode gets a fresh copy."),
        snapshot_panel(270, SNAP_Y, 540, SNAP_H, active=True),
        panel(LANE_L, LANE_Y, LANE_W, LANE_H, active=True, color=BLUE, title="UNSIGNED PATH"),
        panel(LANE_R, LANE_Y, LANE_W, LANE_H, active=True, color=TEAL, title="SIGNED PATH"),
        stage_arrows(t, copy=True),
    ]
    out.append(group(lane_copy_body(LANE_L, LANE_Y, BLUE, False), smooth(0.5, 1.0, t)))
    out.append(group(lane_copy_body(LANE_R, LANE_Y, TEAL, True), smooth(0.6, 1.1, t)))
    out.append(text(540, 980, "Both paths start from the same A/B snapshot.", 22, MUTED, 500,
                    opacity=smooth(1.2, 1.7, t)))
    return "".join(out)


def scene3(t):
    out = [
        stage_title("Unsigned and signed multiply",
                    "MUL reads bytes as unsigned. IMUL reads them as signed i8."),
        snapshot_panel(270, SNAP_Y, 540, SNAP_H, active=True),
        lane_panel(LANE_L, LANE_Y, LANE_W, LANE_H, "MUL · UNSIGNED", BLUE),
        lane_panel(LANE_R, LANE_Y, LANE_W, LANE_H, "IMUL · SIGNED", TEAL),
        stage_arrows(t, copy=False),
    ]
    out.append(multiply_body(LANE_L, LANE_Y, BLUE, False, t))
    out.append(multiply_body(LANE_R, LANE_Y, TEAL, True, t))
    # Shared low byte pulse.
    if t > 1.8:
        out.append(rect(LANE_L + 234, LANE_Y + 136, 196, 98, "none", AMBER, rx=12, sw=4,
                        opacity=0.45 * clamp((t - 1.8) * 2)))
        out.append(rect(LANE_R + 234, LANE_Y + 136, 196, 98, "none", AMBER, rx=12, sw=4,
                        opacity=0.45 * clamp((t - 1.8) * 2)))
    out.append(text(540, 982, "Shared low byte A = 0x44. The high byte and overflow flags differ.", 22, AMBER, 600,
                    opacity=smooth(2.2, 2.8, t)))
    return "".join(out)


def scene4(t):
    out = [
        stage_title("Unsigned and signed divide",
                    "DIV and IDIV put the quotient in A and remainder in B."),
        snapshot_panel(270, SNAP_Y, 540, SNAP_H, active=True, reset=1.0 if t < 0.8 else 0.0),
        lane_panel(LANE_L, LANE_Y, LANE_W, LANE_H, "DIV · UNSIGNED", BLUE),
        lane_panel(LANE_R, LANE_Y, LANE_W, LANE_H, "IDIV · SIGNED", TEAL),
        stage_arrows(t, copy=True),
    ]
    out.append(divide_body(LANE_L, LANE_Y, BLUE, False, t))
    out.append(divide_body(LANE_R, LANE_Y, TEAL, True, t))
    out.append(text(540, 982, "A = quotient, B = remainder. IDIV truncates toward zero.", 22, AMBER, 600,
                    opacity=smooth(2.2, 2.8, t)))
    return "".join(out)


def scene5(t):
    out = [
        stage_title("What Z, S, C, V mean",
                    "Z and S describe the result in A. C and V depend on the operation."),
        flag_card(60, 270, "Z", "Result is zero?", "MUL 0x0444 → Z = 0", GREEN, opacity=smooth(0.1, 0.5, t)),
        flag_card(560, 270, "S", "Bit 7 of result is set?", "IDIV 0xF2 → S = 1", AMBER, opacity=smooth(0.3, 0.7, t)),
        flag_card(60, 530, "C", "Carry, borrow, or high byte?", "MUL 0x0444 → C = 1", BLUE, opacity=smooth(0.5, 0.9, t)),
        flag_card(560, 530, "V", "Signed overflow / divide error?", "IMUL 0xFD44 → V = 1", RED, opacity=smooth(0.7, 1.1, t)),
        text(540, 860, "Every ALU operation writes all four flags.", 32, TEXT, 700, opacity=smooth(1.4, 1.9, t)),
        text(540, 902, "No stale flags from an earlier instruction.", 21, MUTED, 500, opacity=smooth(1.7, 2.2, t)),
    ]
    return "".join(out)


def scene6(t):
    out = []
    # Edge case first half.
    edge_a = 1 - smooth(1.8, 2.0, t)
    if edge_a > 0.001:
        edge = [
            stage_title("One edge case", "Division by zero is reported in V."),
            panel(120, 300, 840, 340, active=True, color=RED, title="DIV / IDIV BY ZERO"),
            text(540, 466, "A and B stay unchanged.", 32, TEXT, 700),
            text(540, 512, "A = 0x9C    B = 0x00", 26, MUTED, 600),
            flag_row(210, 548, 660, [0, 1, 0, 1]),
            text(540, 662, "V = 1 marks the error. Z and S describe the unchanged A.", 19, MUTED, 500),
        ]
        out.append(group("".join(edge), edge_a))
    # End card second half.
    end_a = smooth(2.0, 2.35, t)
    if end_a > 0.001:
        end = [
            text(540, 480, "Signed and unsigned math,", 50, TEXT, 700),
            text(540, 550, "handled by the ALU.", 50, TEXT, 700),
            text(540, 640, "MUL  ·  IMUL  ·  DIV  ·  IDIV", 28, AMBER, 600),
            rect(390, 710, 300, 10, AMBER, "none", rx=5, sw=1, opacity=0.8),
            text(540, 770, "Same bits. Different number.", 23, MUTED, 500),
        ]
        out.append(group("".join(end), end_a))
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
        background(),
        brand(),
    ]
    a1 = 1 - smooth(2.7, 3.0, t)
    a2 = smooth(2.7, 3.0, t) * (1 - smooth(4.7, 5.0, t))
    a3 = smooth(4.7, 5.0, t) * (1 - smooth(9.7, 10.0, t))
    a4 = smooth(9.7, 10.0, t) * (1 - smooth(15.7, 16.0, t))
    a5 = smooth(15.7, 16.0, t) * (1 - smooth(19.7, 20.0, t))
    a6 = smooth(19.7, 20.0, t)
    if a1 > 0:
        out.append(group(scene1(t), a1, 1.0 + 0.012 * smooth(0, 3.0, t), 540, 590))
    t2 = max(0, t - 3.0)
    if a2 > 0:
        out.append(group(scene2(t2), a2, 1.0 + 0.012 * smooth(0, 2.0, t2), 540, 590))
    t3 = max(0, t - 5.0)
    if a3 > 0:
        out.append(group(scene3(t3), a3, 1.0 + 0.012 * smooth(0, 5.0, t3), 540, 590))
    t4 = max(0, t - 10.0)
    if a4 > 0:
        out.append(group(scene4(t4), a4, 1.0 + 0.012 * smooth(0, 6.0, t4), 540, 590))
    t5 = max(0, t - 16.0)
    if a5 > 0:
        out.append(group(scene5(t5), a5, 1.0 + 0.012 * smooth(0, 4.0, t5), 540, 590))
    t6 = max(0, t - 20.0)
    if a6 > 0:
        out.append(group(scene6(t6), a6, 1.0, 540, 590))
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
    (SVG_DIR / "poster.svg").write_text(render_at(7.5))
    subprocess.run(["rsvg-convert", "-w", str(W), str(SVG_DIR / "poster.svg"),
                    "-o", str(OUT / "poster.png")], check=True)
    print(f"rendered {FRAMES} frames + poster")


if __name__ == "__main__":
    main()
