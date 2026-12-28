#!/usr/bin/env python3
"""NOVA-8 interrupt film v2: focused state-change shots, 1080x1350, 30 fps, 21 s."""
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


def timer(x, y, w, h, active=False):
    out = [panel(x, y, w, h, active, AMBER, "TIMER")]
    cx, cy = x + w * 0.5, y + h * 0.57
    out.append(rect(x + 22, y + 48, w - 44, h - 78, "#1A1720", "#4A3A19", rx=14, sw=2))
    out.append(f'<circle cx="{cx}" cy="{cy}" r="40" fill="#2A2214" stroke="{AMBER}" stroke-width="3"/>')
    out.append(f'<circle cx="{cx}" cy="{cy}" r="29" fill="none" stroke="#6B5A30" stroke-width="2"/>')
    out.append(line(cx, cy, cx, cy - 24, AMBER, 3))
    out.append(line(cx, cy, cx + 20, cy + 12, AMBER, 3))
    out.append(text(x + w / 2, y + h - 20, "IRQ0", 24, AMBER, 700))
    return "".join(out)


def main_loop_card(x, y, w, h, active=False, scale=1.0):
    out = [panel(x, y, w, h, active, AMBER, "MAIN LOOP")]
    out.append(text(x + 24, y + 84, "0x0823", 30, AMBER, 700, "start"))
    out.append(text(x + 24, y + 130, "JMP 0x0823", 25, TEXT, 600, "start"))
    out.append(text(x + w - 24, y + h - 22, "PC = 0x0823", 18, MUTED, 500, "end"))
    return "".join(out)


def state_row(x, y, w, label, value, color, fs=25):
    return (
        rect(x, y, w, 50, "#111C33", "#2B3A57", rx=10, sw=2)
        + text(x + 18, y + 33, label, 18, MUTED, 500, "start")
        + text(x + w - 18, y + 34, value, fs, color, 700, "end")
    )


def controller_closeup(x, y, w, h, irr, imr, isr, req, ack, active=False):
    out = [panel(x, y, w, h, active, PURPLE, "IRQ CONTROLLER")]
    # small IRQ badges
    out.append(rect(x + 22, y + 46, 118, 34, "#3A1620", RED, rx=8, sw=2))
    out.append(text(x + 81, y + 69, "IRQ0", 17, "#FDBA74", 700))
    out.append(text(x + w - 22, y + 70, "IRQ0 line", 15, MUTED, 500, "end"))
    rows = [
        ("IRR", irr, "#FDBA74"),
        ("IMR", imr, "#FDE68A"),
        ("ISR (in service)", isr, "#86EFAC"),
        ("CPU int_req", req, AMBER),
        ("CPU int_ack", ack, AMBER),
    ]
    for i, (label, value, color) in enumerate(rows):
        out.append(state_row(x + 22, y + 92 + i * 58, w - 44, label, str(value), color, 26))
    return "".join(out)


def cpu_finish_panel(x, y, w, h, progress, active=False):
    out = [panel(x, y, w, h, active, PURPLE, "CPU")]
    out.append(cpu(x + 66, y + 52, w - 132, 170, active))
    out.append(text(x + w / 2, y + 270, "JMP 0x0823", 25, AMBER, 700))
    out.append(text(x + w / 2, y + 306, "current instruction", 18, MUTED, 500))
    out.append(rect(x + 30, y + 334, w - 60, 10, "#1D2B46", "none", rx=5, sw=1))
    out.append(rect(x + 30, y + 334, (w - 60) * progress, 10, AMBER, "none", rx=5, sw=1))
    if progress >= 0.999:
        out.append(text(x + w / 2, y + 390, "✓ instruction complete", 20, GREEN, 700))
    else:
        out.append(text(x + w / 2, y + 390, "finish the instruction first", 18, MUTED, 500))
    return "".join(out)


def stack_closeup(x, y, w, h, sp, rows, active=False, status=None):
    out = [panel(x, y, w, h, active, BLUE, "STACK")]
    out.append(text(x + 24, y + 78, "SP", 18, MUTED, 500, "start"))
    out.append(text(x + 78, y + 82, sp, 28, BLUE, 700, "start"))
    if status:
        out.append(text(x + w - 24, y + 78, status, 18, MUTED, 500, "end"))
    for i, (addr, value, visible) in enumerate(rows):
        if not visible:
            continue
        yy = y + 110 + i * 74
        out.append(rect(x + 24, yy, w - 48, 58, "#101B33", "#36558A", rx=10, sw=2))
        out.append(text(x + 42, yy + 38, addr, 21, "#93C5FD", 600, "start"))
        out.append(text(x + 180, yy + 38, value, 24, BLUE, 700, "start"))
    out.append(text(x + 24, y + h - 28, "PC is saved as two bytes", 17, MUTED, 500, "start"))
    return "".join(out)


def pc_card(x, y, w, h, active=False):
    out = [panel(x, y, w, h, active, AMBER, "PROGRAM COUNTER")]
    out.append(text(x + w / 2, y + 96, "0x0823", 42, AMBER, 700))
    out.append(text(x + 28, y + 160, "PCH", 16, MUTED, 500, "start"))
    out.append(text(x + 86, y + 160, "0x08", 26, BLUE, 700, "start"))
    out.append(text(x + 28, y + 210, "PCL", 16, MUTED, 500, "start"))
    out.append(text(x + 86, y + 210, "0x23", 26, BLUE, 700, "start"))
    out.append(text(x + w / 2, y + h - 24, "saved after the instruction", 15, MUTED, 500))
    return "".join(out)


def vector_closeup(x, y, w, h, active=False, pc_done=1.0):
    out = [panel(x, y, w, h, active, GREEN, "VECTOR TABLE")]
    out.append(text(x + 30, y + 90, "IRQ0 → vector at 0x0800", 21, "#86EFAC", 600, "start"))
    out.append(text(x + 30, y + 154, "0x0800", 23, "#86EFAC", 600, "start"))
    out.append(text(x + 190, y + 154, "0x51", 27, GREEN, 700, "start"))
    out.append(text(x + 30, y + 206, "0x0801", 23, "#86EFAC", 600, "start"))
    out.append(text(x + 190, y + 206, "0x08", 27, GREEN, 700, "start"))
    out.append(rect(x + 30, y + 250, w - 60, 76, "#0B2A23", "#1D6B5B", rx=12, sw=2, opacity=pc_done))
    out.append(text(x + w / 2, y + 300, "PC = 0x0851", 34, GREEN, 700, opacity=pc_done))
    out.append(text(x + w / 2, y + 350, "handler entry", 18, "#86EFAC", 500, opacity=pc_done))
    return "".join(out)


def handler_closeup(x, y, w, h, active=False, reveal=1.0):
    out = [panel(x, y, w, h, active, TEAL, "HANDLER")]
    out.append(text(x + 26, y + 92, "Handler @ 0x0851", 28, TEAL, 700, "start"))
    out.append(text(x + 26, y + 144, "Hardware saved PC only.", 21, MUTED, 500, "start"))
    out.append(text(x + 26, y + 184, "Handler code saves A/B/C", 21, MUTED, 500, "start"))
    out.append(text(x + 26, y + 219, "and flags if it needs them.", 21, "#99F6E4", 600, "start"))
    for i, label in enumerate(["A", "B", "C"]):
        out.append(rect(x + 26 + i * 70, y + 250, 58, 54, "#0D2E2A", TEAL2, rx=10, sw=2, opacity=reveal))
        out.append(text(x + 55 + i * 70, y + 286, label, 23, "#99F6E4", 700, opacity=reveal))
    out.append(rect(x + 244, y + 250, 170, 54, "#2A2214", AMBER, rx=10, sw=2, opacity=reveal))
    out.append(text(x + 329, y + 287, "Z C S V", 23, "#FDE68A", 700, opacity=reveal))
    out.append(text(x + 26, y + 346, "then run the handler code", 18, MUTED, 500, "start", opacity=clamp(reveal * 2 - 0.4)))
    return "".join(out)


def packet(cx, cy, color=AMBER, r=7):
    return (
        f'<circle cx="{cx:.1f}" cy="{cy:.1f}" r="{r * 4.6:.1f}" fill="{color}" opacity="0.12"/>'
        f'<circle cx="{cx:.1f}" cy="{cy:.1f}" r="{r * 2.2:.1f}" fill="{color}" opacity="0.28"/>'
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
        text(76, 86, "interrupts", 13, MUTED, 500, "start"),
        text(1026, 63, "A CONTROLLED DETOUR", 14, MUTED, 600, "end", letter_spacing="2"),
    ])


def progress(t):
    p = clamp(t / DURATION)
    return "".join([
        rect(54, 1307, 972, 4, "#1A253C", "none", rx=2, sw=1),
        rect(54, 1307, 972 * p, 4, AMBER, "none", rx=2, sw=1),
    ])


def state_timeline(x, y, w, steps, active):
    n = len(steps)
    gap = 24
    bw = (w - gap * (n - 1)) / n
    out = []
    for i, (label, value) in enumerate(steps):
        bx = x + i * (bw + gap)
        is_active = i == active
        fill = "#241A0B" if is_active else "#111C33"
        stroke = AMBER if is_active else "#2B3A57"
        out.append(rect(bx, y, bw, 118, fill, stroke, rx=14, sw=3 if is_active else 2))
        out.append(text(bx + 18, y + 32, label, 18, MUTED if not is_active else AMBER, 600, "start"))
        for j, line in enumerate(value.split("\n")):
            out.append(text(bx + 18, y + 68 + j * 28, line, 21, TEXT, 600, "start"))
        if i < n - 1:
            out.append(arrow(bx + bw + 2, y + 59, bx + bw + gap - 2, y + 59, AMBER, 2.5))
    return "".join(out)


# --- Scene 1: full composition, hook --------------------------------------

def scene1(t):
    out = []
    out.append(text(540, 195, "A timer fires. Does the CPU stop?", 46, TEXT, 700, opacity=smooth(0, 0.3, t)))
    out.append(text(540, 245, "The CPU is in the middle of an instruction.", 24, MUTED, 500, opacity=smooth(0.15, 0.5, t)))
    op = smooth(0.1, 0.4, t)
    out.append(f'<g opacity="{op:.3f}">')
    out.append(main_loop_card(54, 330, 430, 160, active=True))
    out.append("</g>")
    out.append(f'<g opacity="{smooth(0.35, 0.65, t):.3f}">')
    out.append(timer(54, 610, 188, 180, active=True))
    out.append("</g>")
    out.append(f'<g opacity="{smooth(0.45, 0.75, t):.3f}">')
    out.append(controller_closeup(286, 585, 270, 400, "0x01", "0x00", "—", 0, 0, active=True))
    out.append("</g>")
    out.append(f'<g opacity="{smooth(0.6, 0.9, t):.3f}">')
    out.append(cpu_finish_panel(600, 575, 380, 330, 0.15 + 0.30 * smooth(0.8, 2.2, t), active=True))
    out.append("</g>")
    out.append(arrow(242, 700, 286, 700, AMBER, 3))
    out.append(text(264, 682, "IRQ0", 15, AMBER, 600, opacity=smooth(0.7, 1.0, t)))
    if 0.8 < t < 1.5:
        px = 242 + (286 - 242) * smooth(0.8, 1.2, t)
        out.append(packet(px, 700, AMBER, 6))
    out.append(text(540, 1045, "IRQ0 is pending. The current instruction continues.", 27, TEXT, 600, opacity=smooth(1.3, 1.8, t)))
    return "".join(out)


def scene2(t):
    out = []
    out.append(text(540, 165, "The controller picks IRQ0", 52, TEXT, 700, opacity=smooth(0, 0.3, t)))
    selected = t >= 0.35
    finished = t >= 1.4
    irr = "0x00" if selected else "0x01"
    imr = "0x00"
    isr = "IRQ0" if selected else "—"
    req = 1 if selected and not finished else 0
    ack = 1 if finished else 0
    if t < 0.35:
        subtitle = "IRR = 0x01. IMR = 0x00. ISR = —. Select, then finish the instruction."
    elif t < 1.4:
        subtitle = "IRR = 0x00. ISR = IRQ0. Finish the instruction first."
    else:
        subtitle = "Instruction complete: CPU int_ack = 1. The CPU will handle the interrupt."
    out.append(text(540, 212, subtitle, 21, MUTED, 500, opacity=smooth(0.1, 0.4, t)))
    out.append(controller_closeup(54, 260, 560, 530, irr, imr, isr, req, ack, active=True))
    if 0.1 < t < 0.35:
        px = 54 + 24 + 80 + 300 * smooth(0.1, 0.35, t)
        out.append(packet(px, 468, AMBER, 5))
    out.append(arrow(614, 500, 650, 500, AMBER, 2.5))
    if 0.35 < t < 0.9:
        pv = smooth(0.35, 0.9, t)
        out.append(packet(618 + 28 * pv, 500, AMBER, 5))
    out.append(cpu_finish_panel(650, 285, 380, 500, 0.45 + 0.55 * smooth(0.5, 1.4, t), active=True))
    cap = ("IRR = 0x00; ISR = IRQ0; CPU int_req = 1." if t < 1.4
           else "int_ack = 1: the CPU may handle the interrupt now.")
    out.append(text(54, 826, cap, 21, "#FDE68A", 500, "start", opacity=smooth(0.4, 0.7, t)))
    out.append(text(650, 826, "int_req = 1; finish instruction; int_ack = 1.", 19, MUTED, 500, "start", opacity=smooth(0.8, 1.2, t)))
    tl_active = 0 if t < 0.35 else (1 if t < 1.4 else 2)
    out.append(state_timeline(54, 900, 972, [
        ("pending", "IRR = 0x01"),
        ("selected", "IRR = 0x00 · ISR = IRQ0\nCPU int_req = 1"),
        ("instruction done", "CPU int_ack = 1"),
    ], tl_active))
    if t > 2.2:
        p = smooth(2.2, 2.8, t)
        out.append(packet(340, 760 + 90 * p, AMBER, 7))
        out.append(text(540, 1110, "Then the CPU accepts the interrupt.", 24, TEXT, 600, opacity=smooth(2.2, 2.6, t)))
    return "".join(out)


def scene3(t):
    out = []
    out.append(text(540, 150, "Save PC on the stack", 52, TEXT, 700, opacity=smooth(0, 0.3, t)))
    out.append(text(540, 199, "Push PCH first, then PCL. SP moves from 0xDFFF to 0xDFFD.", 22, MUTED, 500, opacity=smooth(0.1, 0.4, t)))
    out.append(pc_card(54, 270, 360, 400, active=True))
    high_vis = t >= 0.7
    low_vis = t >= 1.5
    sp = "0xDFFF" if t < 0.7 else ("0xDFFE" if t < 1.5 else "0xDFFD")
    rows = [("0xDFFE", "PCH 08", high_vis), ("0xDFFD", "PCL 23", low_vis)]
    out.append(stack_closeup(470, 270, 550, 520, sp, rows, active=True, status="ISR = IRQ0 · int_ack 1"))
    if 0.4 < t < 1.5:
        p = smooth(0.4, 0.8, t)
        out.append(packet(380 + 90 * p, 430, BLUE, 6))
    out.append(text(640, 840, "SP = 0xDFFE after PCH; SP = 0xDFFD after PCL.", 20, MUTED, 500, opacity=smooth(1.0, 1.5, t)))
    out.append(text(640, 888, "The handler is not entered yet; ISR is still IRQ0.", 18, MUTED, 500, opacity=smooth(1.8, 2.3, t)))
    return "".join(out)


def scene4(t):
    out = []
    out.append(text(540, 150, "The vector points to 0x0851", 50, TEXT, 700, opacity=smooth(0, 0.3, t)))
    out.append(text(540, 199, "Read IRQ0's vector bytes, load PC, then let the handler run.", 22, MUTED, 500, opacity=smooth(0.1, 0.4, t)))
    out.append(vector_closeup(54, 275, 560, 450, active=True, pc_done=smooth(0.5, 1.0, t)))
    out.append(panel(650, 275, 350, 450, active=t > 0.9, color=PURPLE, title="CPU"))
    out.append(cpu(700, 330, 250, 190, active=t > 0.9))
    out.append(text(825, 560, "PC = 0x0851", 25, AMBER, 700, opacity=smooth(0.8, 1.1, t)))
    out.append(text(825, 600, "handler entry", 18, MUTED, 500, opacity=smooth(1.0, 1.3, t)))
    # ISR clears after handle_interrupt finishes and before handler code runs
    status = "ISR = IRQ0 · int_ack 1" if t < 1.0 else "ISR — · int_ack 0"
    out.append(rect(54, 790, 946, 58, "#111C33", "#2B3A57", rx=12, sw=2))
    out.append(text(78, 828, status, 22, "#FDE68A", 600, "start"))
    out.append(text(970, 828, "controller state", 16, MUTED, 500, "end"))
    if 1.0 < t < 1.5:
        pv = smooth(1.0, 1.5, t)
        out.append(packet(620 + 26 * pv, 500, GREEN, 6))
    out.append(text(540, 930, "After the handler address is loaded, ISR clears.", 22, TEXT, 600, opacity=smooth(1.4, 1.9, t)))
    return "".join(out)


def scene5(t):
    out = []
    out.append(text(540, 150, "The handler runs at 0x0851", 50, TEXT, 700, opacity=smooth(0, 0.3, t)))
    out.append(text(540, 199, "Hardware saved the PC. Handler preserves what it changes, if needed.", 22, MUTED, 500, opacity=smooth(0.1, 0.4, t)))
    out.append(panel(54, 275, 360, 450, active=True, color=PURPLE, title="CPU"))
    out.append(cpu(100, 340, 260, 190, active=True))
    out.append(text(234, 570, "PC = 0x0851", 26, AMBER, 700))
    out.append(text(234, 610, "handler running", 18, MUTED, 500))
    out.append(handler_closeup(450, 275, 550, 450, active=True, reveal=smooth(0.4, 0.9, t)))
    out.append(rect(54, 790, 946, 58, "#111C33", "#2B3A57", rx=12, sw=2))
    out.append(text(78, 828, "ISR — · int_ack 0", 22, "#FDE68A", 600, "start"))
    out.append(text(444, 930, "Hardware does not save A/B/C or flags.", 22, TEXT, 600, opacity=smooth(1.3, 1.8, t)))
    return "".join(out)


def scene6(t):
    out = []
    out.append(text(540, 150, "RET returns to 0x0823", 52, TEXT, 700, opacity=smooth(0, 0.3, t)))
    out.append(text(540, 199, "Pop PCL, then PCH. SP returns to 0xDFFF; the JMP loop resumes.", 22, MUTED, 500, opacity=smooth(0.1, 0.4, t)))
    low_pop = t >= 0.5
    high_pop = t >= 1.0
    sp = "0xDFFD" if t < 0.5 else ("0xDFFE" if t < 1.0 else "0xDFFF")
    rows = [("0xDFFE", "PCH 08", not high_pop), ("0xDFFD", "PCL 23", not low_pop)]
    out.append(stack_closeup(54, 270, 490, 500, sp, rows, active=True, status="RET · ISR — · int_ack 0"))
    out.append(main_loop_card(590, 300, 436, 200, active=t > 1.0))
    out.append(text(590, 570, "PC = 0x0823", 30, AMBER, 700, "start", opacity=smooth(1.0, 1.3, t)))
    out.append(text(590, 610, "JMP 0x0823", 22, MUTED, 500, "start", opacity=smooth(1.0, 1.3, t)))
    out.append(arrow(548, 700, 590, 700, AMBER, 3))
    out.append(text(606, 706, "main resumes", 20, MUTED, 500, "start", opacity=smooth(1.1, 1.5, t)))
    if 0.9 < t < 1.4:
        pr = smooth(0.9, 1.4, t)
        out.append(packet(552 + 34 * pr, 700, AMBER, 6))
    return "".join(out)


def endcard(t):
    a1 = smooth(0, 0.15, t)
    a2 = smooth(0.1, 0.35, t)
    return "".join([
        f'<g opacity="{a1:.3f}">' + text(540, 500, "NOT A RESTART.", 42, MUTED, 600) + "</g>",
        f'<g opacity="{a2:.3f}">'
        + text(540, 600, "A CONTROLLED DETOUR.", 58, TEXT, 700)
        + text(540, 670, "finish  →  save PC  →  vector  →  handler  →  RET", 22, MUTED, 500)
        + "</g>",
        rect(392, 760, 296, 12, AMBER, "none", rx=6, sw=1, opacity=clamp((t - 0.25) * 3) * 0.8),
        text(540, 812, "NOVA-8 · interrupts", 20, AMBER, 600, opacity=clamp((t - 0.3) * 3)),
    ])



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
    a1 = 1 - smooth(2.2, 2.5, t)
    a2 = smooth(2.2, 2.5, t) * (1 - smooth(5.2, 5.5, t))
    a3 = smooth(5.2, 5.5, t) * (1 - smooth(8.7, 9.0, t))
    a4 = smooth(8.7, 9.0, t) * (1 - smooth(11.7, 12.0, t))
    a5 = smooth(11.7, 12.0, t) * (1 - smooth(14.7, 15.0, t))
    a6 = smooth(14.7, 15.0, t) * (1 - smooth(16.9, 17.2, t))
    a7 = smooth(16.9, 17.2, t)
    if a1 > 0:
        out.append(group(scene1(t), a1, 1.0 + 0.02 * smooth(0, 2.5, t), 540, 620))
    t2 = max(0, t - 2.5)
    if a2 > 0:
        out.append(group(scene2(t2), a2, 1.0 + 0.02 * smooth(0, 3.0, t2), 540, 600))
    t3 = max(0, t - 5.5)
    if a3 > 0:
        out.append(group(scene3(t3), a3, 1.0 + 0.02 * smooth(0, 3.5, t3), 540, 600))
    t4 = max(0, t - 9.0)
    if a4 > 0:
        out.append(group(scene4(t4), a4, 1.0 + 0.02 * smooth(0, 3.0, t4), 540, 600))
    t5 = max(0, t - 12.0)
    if a5 > 0:
        out.append(group(scene5(t5), a5, 1.0 + 0.02 * smooth(0, 3.0, t5), 540, 600))
    t6 = max(0, t - 15.0)
    if a6 > 0:
        out.append(group(scene6(t6), a6, 1.0 + 0.02 * smooth(0, 2.2, t6), 540, 600))
    t7 = max(0, t - 17.2)
    if a7 > 0:
        out.append(group(endcard(t7), a7, 1.0, 540, 600))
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
    (SVG_DIR / "poster.svg").write_text(render_at(4.0))
    subprocess.run(["rsvg-convert", "-w", str(W), str(SVG_DIR / "poster.svg"),
                    "-o", str(OUT / "poster.png")], check=True)
    print(f"rendered {FRAMES} frames + poster")


if __name__ == "__main__":
    main()
