#!/usr/bin/env python3
"""Simple 5-slide NOVA-8 interrupt explainer (static + animation)."""
from __future__ import annotations

import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))

from explain_comparison_simple import (
    H,
    W,
    arrow,
    ease,
    group,
    icon,
    icon_badge,
    rect,
    seg,
    text,
)

FPS = 20
SLIDE_SECONDS = 5.0
ANIM_SECONDS = 3.0
OUT = Path("/tmp/nova8-interrupt-simple")
SVG_DIR = OUT / "svg"
PNG_DIR = OUT / "png"
SVG_DIR.mkdir(parents=True, exist_ok=True)
PNG_DIR.mkdir(parents=True, exist_ok=True)

SLIDE_COLORS = ["#B45309", "#B45309", "#4338CA", "#1D4ED8", "#047857"]
SLIDE_TITLES = [
    "1 · An interrupt is a detour",
    "2 · A device raises an IRQ",
    "3 · The controller picks one",
    "4 · Save PC, load the vector",
    "5 · RET returns to the saved PC",
]
SLIDE_ICONS = ["bell-ring", "timer", "workflow", "save", "rotate-ccw"]


def appear(p, a, b, content, dx=0.0, dy=16.0):
    op = ease(seg(p, a, b))
    return group(content, op, dx * (1 - op), dy * (1 - op))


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
        text(60, 70, "NOVA-8 · Interrupts", 36, "#0F172A", "bold", "start"),
        text(60, 108, "How a device makes the CPU take a detour", 22, "#475569", "normal", "start"),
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


def slide_hook(color, p=1.0):
    body = []
    body.append(appear(p, 0.0, 0.15, text(60, 222, "The CPU finishes the current instruction, runs the handler, then resumes.", 21, "#475569", "normal", "start")))

    main = (
        rect(60, 270, 280, 170, "#EEF2FF", "#4338CA", rx=16)
        + icon("cpu", 80, 286, 24, "#4338CA")
        + text(200, 330, "Main program", 23, "#312E81", "bold")
        + text(200, 365, "PC = 0x0823", 20, "#4338CA")
    )
    handler = (
        rect(400, 270, 280, 170, "#FEF3C7", "#B45309", rx=16)
        + icon("bell-ring", 420, 286, 24, "#B45309")
        + text(540, 330, "Handler", 23, "#78350F", "bold")
        + text(540, 365, "0x0851", 20, "#B45309")
    )
    resume = (
        rect(740, 270, 280, 170, "#EEF2FF", "#4338CA", rx=16)
        + icon("cpu", 760, 286, 24, "#4338CA")
        + text(880, 330, "Main resumes", 23, "#312E81", "bold")
        + text(880, 365, "PC = 0x0823", 20, "#4338CA")
    )
    body.append(appear(p, 0.0, 0.12, main, dy=18))
    body.append(appear(p, 0.22, 0.36, handler, dy=18))
    body.append(appear(p, 0.46, 0.60, resume, dy=18))
    body.append(appear(p, 0.12, 0.24, arrow(340, 355, 400, 355), dy=0))
    body.append(appear(p, 0.12, 0.24, text(370, 335, "IRQ", 17, "#B45309", "bold")))
    body.append(appear(p, 0.36, 0.48, arrow(680, 355, 740, 355), dy=0))
    body.append(appear(p, 0.36, 0.48, text(710, 335, "RET", 17, "#047857", "bold")))

    callout = (
        rect(60, 500, 960, 120, "#FFFBEB", "#F59E0B", rx=16)
        + text(80, 548, "The handler is just a function.", 23, "#78350F", "bold", "start")
        + text(80, 588, "RET returns to the saved PC.", 20, "#78350F", "normal", "start")
    )
    body.append(appear(p, 0.62, 0.80, callout, dy=18))
    body.append(appear(p, 0.80, 0.90, text(60, 700, "IRQ = Interrupt Request   ·   RET = Return from subroutine", 20, "#475569", "normal", "start")))
    return header(0, color, "\n".join(body))


def slide_devices(color, p=1.0):
    body = []
    body.append(appear(p, 0.0, 0.15, text(60, 222, "A device requests attention by raising its IRQ line.", 21, "#475569", "normal", "start")))

    timer = (
        rect(70, 270, 250, 130, "#FEF3C7", "#B45309", rx=16)
        + icon("timer", 90, 286, 24, "#B45309")
        + text(195, 335, "Timer", 24, "#78350F", "bold")
        + text(195, 370, "IRQ0", 18, "#B45309")
    )
    disk = (
        rect(70, 430, 250, 130, "#FEF3C7", "#B45309", rx=16)
        + icon("hard-drive", 90, 446, 24, "#B45309")
        + text(195, 495, "Disk", 24, "#78350F", "bold")
        + text(195, 530, "IRQ1", 18, "#B45309")
    )
    controller = (
        rect(420, 290, 360, 250, "#F5F3FF", "#4338CA", rx=16)
        + icon("workflow", 440, 306, 24, "#4338CA")
        + text(600, 345, "Interrupt controller", 23, "#312E81", "bold")
        + text(600, 385, "IRR  — pending", 19, "#4338CA")
        + text(600, 420, "IMR  — mask", 19, "#4338CA")
        + text(600, 455, "ISR  — in service", 19, "#4338CA")
    )
    cpu = (
        rect(850, 330, 160, 160, "#EEF2FF", "#4338CA", rx=16)
        + icon("cpu", 918, 346, 24, "#4338CA")
        + text(930, 405, "CPU", 24, "#312E81", "bold")
    )
    body.append(appear(p, 0.0, 0.12, timer, dy=18))
    body.append(appear(p, 0.10, 0.22, disk, dy=18))
    body.append(appear(p, 0.12, 0.26, arrow(320, 335, 420, 335), dy=0))
    body.append(appear(p, 0.22, 0.36, arrow(320, 495, 420, 495), dy=0))
    body.append(appear(p, 0.20, 0.34, text(370, 315, "IRQ0", 16, "#B45309", "bold")))
    body.append(appear(p, 0.30, 0.44, text(370, 475, "IRQ1", 16, "#B45309", "bold")))
    body.append(appear(p, 0.30, 0.46, controller, dy=18))
    body.append(appear(p, 0.46, 0.60, cpu, dy=18))
    body.append(appear(p, 0.46, 0.60, arrow(780, 415, 850, 415), dy=0))
    body.append(appear(p, 0.62, 0.80, text(60, 600, "Currently wired: timer = IRQ0, disk = IRQ1.", 20, "#475569", "normal", "start")))
    body.append(appear(p, 0.72, 0.86, text(60, 640, "The controller turns an IRQ line into pending bits.", 19, "#475569", "normal", "start")))
    return header(1, color, "\n".join(body))


def slide_controller(color, p=1.0):
    body = []
    body.append(appear(p, 0.0, 0.15, text(60, 222, "The controller picks the lowest unmasked pending IRQ.", 21, "#475569", "normal", "start")))

    controller = (
        rect(60, 270, 420, 300, "#F5F3FF", "#4338CA", rx=16)
        + icon("workflow", 80, 286, 24, "#4338CA")
        + text(270, 325, "Interrupt controller", 24, "#312E81", "bold")
        + text(270, 380, "IRR   bit 0 = 1   (timer pending)", 19, "#4338CA")
        + text(270, 425, "IMR   bit 0 = 0   (not masked)", 19, "#4338CA")
        + text(270, 470, "ISR   = 0         (in service)", 19, "#4338CA")
        + text(270, 525, "lowest unmasked pending → ISR = 0", 18, "#64748B")
    )
    body.append(appear(p, 0.0, 0.15, controller, dy=18))

    cpu_panel = (
        rect(520, 270, 500, 300, "#EEF2FF", "#4338CA", rx=16)
        + icon("cpu", 540, 286, 24, "#4338CA")
        + text(770, 325, "CPU instruction boundary", 23, "#312E81", "bold")
        + rect(550, 370, 120, 70, "#FFFFFF", "#818CF8", rx=10)
        + text(610, 412, "instr A", 18, "#312E81", "bold")
        + rect(685, 370, 120, 70, "#FFFFFF", "#818CF8", rx=10)
        + text(745, 412, "instr B", 18, "#312E81", "bold")
        + rect(820, 370, 120, 70, "#FFFFFF", "#818CF8", rx=10)
        + text(880, 412, "instr C", 18, "#312E81", "bold")
        + arrow(745, 460, 745, 505)
        + text(770, 545, "finish current instruction, then accept", 17, "#4338CA", "bold")
    )
    body.append(appear(p, 0.18, 0.34, cpu_panel, dy=18))
    body.append(appear(p, 0.46, 0.62, text(60, 630, "int_req set → finish current instruction → int_ack → handle", 20, "#B45309", "bold", "start")))
    body.append(appear(p, 0.62, 0.80, text(60, 675, "No mid-instruction interrupt. One IRQ is in service at a time.", 19, "#475569", "normal", "start")))
    return header(2, color, "\n".join(body))

def slide_vector(color, p=1.0):
    body = []
    body.append(appear(p, 0.0, 0.15, text(60, 222, "The CPU pushes the current PC, then reads the vector table.", 20, "#475569", "normal", "start")))

    stack = (
        rect(60, 270, 450, 400, "#EFF6FF", "#1D4ED8", rx=16)
        + icon("layers", 80, 286, 24, "#1D4ED8")
        + text(285, 325, "Stack", 24, "#1E3A8A", "bold")
        + text(285, 358, "PC = 0x0823", 19, "#1D4ED8")
        + text(285, 390, "push high, then low", 17, "#64748B")
        + rect(80, 420, 410, 70, "#FFFFFF", "#93C5FD", rx=10)
        + text(120, 462, "0xDFFE", 19, "#1E3A8A", "bold", "start")
        + text(350, 462, "PCH = 0x08", 20, "#1D4ED8", "bold")
        + rect(80, 505, 410, 70, "#FFFFFF", "#93C5FD", rx=10)
        + text(120, 547, "0xDFFD", 19, "#1E3A8A", "bold", "start")
        + text(350, 547, "PCL = 0x23", 20, "#1D4ED8", "bold")
        + text(285, 625, "SP: 0xDFFF → 0xDFFD", 19, "#1E3A8A", "bold")
    )
    vector = (
        rect(560, 270, 460, 400, "#F0FDF4", "#047857", rx=16)
        + icon("route", 580, 286, 24, "#047857")
        + text(790, 325, "Vector table @ 0x0800", 23, "#064E3B", "bold")
        + text(790, 358, "address = 0x0800 + 2 × vector", 16, "#047857")
        + rect(580, 410, 420, 80, "#FFFFFF", "#86EFAC", rx=10)
        + text(620, 456, "IRQ0", 20, "#064E3B", "bold", "start")
        + text(980, 456, "0x0800 / 0x0801", 17, "#047857", "bold", "end")
        + rect(580, 510, 420, 80, "#FFFFFF", "#86EFAC", rx=10)
        + text(620, 556, "handler", 20, "#064E3B", "bold", "start")
        + text(980, 556, "0x51, 0x08 → 0x0851", 17, "#047857", "bold", "end")
        + text(790, 630, "PC = 0x0851", 22, "#047857", "bold")
    )
    body.append(appear(p, 0.0, 0.15, stack, dy=18))
    body.append(appear(p, 0.18, 0.34, vector, dy=18))
    callout = (
        rect(60, 710, 960, 110, "#FFFBEB", "#F59E0B", rx=16)
        + text(80, 752, "Hardware saves PC only.", 22, "#78350F", "bold", "start")
        + text(80, 790, "The handler must preserve A / B / C and the flags.", 19, "#78350F", "normal", "start")
    )
    body.append(appear(p, 0.62, 0.80, callout, dy=18))
    return header(3, color, "\n".join(body))


def slide_return(color, p=1.0):
    body = []
    body.append(appear(p, 0.0, 0.15, text(60, 222, "The handler runs, then RET pops the saved PC back into the CPU.", 20, "#475569", "normal", "start")))

    handler = (
        rect(60, 270, 430, 280, "#FEF3C7", "#B45309", rx=16)
        + icon("bell-ring", 80, 286, 24, "#B45309")
        + text(275, 325, "Handler @ 0x0851", 23, "#78350F", "bold")
        + text(275, 385, "save state if needed", 20, "#78350F")
        + text(275, 425, "do the work", 20, "#78350F")
        + text(275, 465, "RET", 22, "#B45309", "bold")
    )
    ret = (
        rect(540, 270, 480, 280, "#ECFDF5", "#047857", rx=16)
        + icon("rotate-ccw", 560, 286, 24, "#047857")
        + text(780, 325, "RET = return from subroutine", 21, "#064E3B", "bold")
        + text(780, 385, "pop low   0x23 → PCL", 20, "#047857")
        + text(780, 425, "pop high  0x08 → PCH", 20, "#047857")
        + text(780, 465, "SP = 0xDFFF", 20, "#064E3B", "bold")
    )
    body.append(appear(p, 0.0, 0.15, handler, dy=18))
    body.append(appear(p, 0.18, 0.34, ret, dy=18))
    resume = (
        rect(60, 610, 960, 100, "#EEF2FF", "#4338CA", rx=16)
        + icon("cpu", 80, 640, 24, "#4338CA")
        + text(540, 670, "Main resumes at PC = 0x0823", 26, "#312E81", "bold")
    )
    body.append(appear(p, 0.48, 0.64, resume, dy=18))
    callout = (
        rect(60, 760, 960, 110, "#FFFBEB", "#F59E0B", rx=16)
        + text(80, 802, "RET restores the PC, not A / B / C or flags.", 21, "#78350F", "bold", "start")
        + text(80, 840, "The handler must preserve them.", 19, "#78350F", "normal", "start")
    )
    body.append(appear(p, 0.64, 0.82, callout, dy=18))
    return header(4, color, "\n".join(body))


def render_slide(n, progress=1.0, bar_progress=None):
    color = SLIDE_COLORS[n]
    if n == 0:
        svg = slide_hook(color, progress)
    elif n == 1:
        svg = slide_devices(color, progress)
    elif n == 2:
        svg = slide_controller(color, progress)
    elif n == 3:
        svg = slide_vector(color, progress)
    else:
        svg = slide_return(color, progress)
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
