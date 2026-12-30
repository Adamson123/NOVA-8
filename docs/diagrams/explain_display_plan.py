#!/usr/bin/env python3
"""Build a visual implementation plan for the NOVA-8 monochrome display."""
from __future__ import annotations

import importlib.util
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("alu_film", ROOT / "explain_alu_film.py")
film = importlib.util.module_from_spec(spec)
spec.loader.exec_module(film)

W, H = film.W, film.H
TEXT, MUTED, AMBER = film.TEXT, film.MUTED, film.AMBER
BLUE, TEAL, GREEN, RED, PURPLE = film.BLUE, film.TEAL, film.GREEN, film.RED, film.PURPLE
FONT = film.FONT


def svg_page(body):
    return "\n".join([
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}" viewBox="0 0 {W} {H}">',
        '<defs>',
        '<radialGradient id="glow" cx="0.5" cy="0.30" r="0.8">'
        '<stop offset="0" stop-color="#182B5E" stop-opacity="0.95"/>'
        '<stop offset="0.55" stop-color="#0A1329" stop-opacity="0.65"/>'
        '<stop offset="1" stop-color="#050814" stop-opacity="0"/>'
        '</radialGradient>',
        '<pattern id="grid" width="54" height="54" patternUnits="userSpaceOnUse">'
        '<path d="M54 0H0V54" fill="none" stroke="#2A3B60" stroke-width="1" opacity="0.35"/></pattern>',
        '<pattern id="checker" width="16" height="16" patternUnits="userSpaceOnUse">'
        '<rect width="16" height="16" fill="#000000"/>'
        '<rect width="8" height="8" fill="#FFFFFF"/>'
        '<rect x="8" y="8" width="8" height="8" fill="#FFFFFF"/>'
        '</pattern>',
        '</defs>',
        film.background(),
        brand(),
        body,
        '</svg>',
    ])


def brand():
    return "".join([
        film.rect(54, 38, 8, 56, TEAL, "none", rx=4, sw=1),
        film.text(76, 63, "NOVA-8", 22, TEXT, 700, "start"),
        film.text(76, 86, "display", 13, MUTED, 500, "start"),
        film.text(1026, 63, "320×200 · 1-BIT", 14, MUTED, 600, "end", letter_spacing="2"),
    ])


def footer(page):
    return "".join([
        film.line(54, 1262, 1026, 1262, "#263654", 1.5, opacity=0.8),
        film.text(54, 1294, "NOVA-8 · monochrome display plan", 14, MUTED, 500, "start"),
        film.text(1026, 1294, f"{page} / 3", 14, MUTED, 600, "end"),
    ])


def page1():
    out = [
        film.text(540, 170, "One screen. Three layers.", 48, TEXT, 700),
        film.text(540, 218, "The CPU writes memory. A controller scans it. Dioxus is only the monitor.", 20, MUTED, 500),
    ]
    boxes = [
        (40, "CPU", "writes bytes", "existing stores", PURPLE),
        (290, "VRAM", "8 KB", "0xE000–0xFFFF", AMBER),
        (540, "DISPLAY", "scanout", "1 bit per pixel", TEAL),
        (790, "MONITOR", "canvas", "30–60 Hz snapshot", BLUE),
    ]
    for x, title, line1, line2, color in boxes:
        out.append(film.panel(x, 290, 210, 180, active=True, color=color, title=title))
        out.append(film.text(x + 105, 378, line1, 25, color, 700))
        out.append(film.text(x + 105, 416, line2, 16, MUTED, 500))
    for x in (250, 500, 750):
        out.append(film.arrow(x, 382, x + 38, 382, MUTED, 2.5))
    out.append(film.text(540, 520, "The CPU never calls the UI. It only writes VRAM.", 24, AMBER, 600))
    out.append(film.text(80, 590, "THE 64 KB ADDRESS SPACE", 17, MUTED, 700, "start", letter_spacing="1"))
    out.append(film.rect(80, 630, 920, 96, "#111C33", "#2B3A57", rx=12, sw=2))
    # Schematic bar: ROM / RAM / VRAM with the last block highlighted.
    out.append(film.rect(80, 630, 30, 96, "#263654", "#2B3A57", rx=0, sw=0))
    out.append(film.rect(110, 630, 775, 96, "#13304A", "#2B3A57", rx=0, sw=0))
    out.append(film.rect(885, 630, 115, 96, "#3A2A10", AMBER, rx=0, sw=0))
    out.append(film.text(95, 686, "ROM", 14, MUTED, 600))
    out.append(film.text(500, 686, "RAM · 0x0800–0xDFFF", 18, "#BFDBFE", 600))
    out.append(film.text(942, 686, "VRAM", 16, "#FDE68A", 700))
    out.append(film.text(80, 610, "ROM 0x0000–0x07FF", 14, MUTED, 500, "start"))
    out.append(film.text(1026, 610, "VRAM 0xE000–0xFFFF · 8 KB", 14, AMBER, 500, "end"))
    out.append(film.text(540, 760, "Stack starts at 0xDFFF, immediately below VRAM.", 20, MUTED, 500))
    # Three bottom cards.
    cards = [
        (60, "NO NEW OPCODES", "Existing stores write pixels.", PURPLE),
        (390, "INDEPENDENT SCANOUT", "The CPU never waits.", TEAL),
        (720, "65,536 PIXELS", "8 KB at 1 bit per pixel.", AMBER),
    ]
    out.append(film.text(60, 850, "Why this fits NOVA-8", 17, MUTED, 700, "start", letter_spacing="1"))
    for x, title, body, color in cards:
        out.append(film.panel(x, 880, 300, 160, active=True, color=color, title=title))
        out.append(film.text(x + 24, 970, body, 20, TEXT, 500, "start"))
    out.append(footer(1))
    return svg_page("".join(out))


def page2():
    out = [
        film.text(540, 170, "The 320×200 screen", 48, TEXT, 700),
        film.text(540, 218, "One byte = eight pixels. One row = forty bytes. One frame = 8,000 bytes.", 20, MUTED, 500),
        film.text(80, 285, "ONE BYTE", 17, MUTED, 700, "start", letter_spacing="1"),
        film.text(1002, 285, "bit 7 is leftmost", 16, MUTED, 500, "end"),
    ]
    # Byte with 8 pixels.
    bits = "10101010"
    for i, bit in enumerate(bits):
        x = 200 + i * 84
        out.append(film.rect(x, 315, 76, 92, "#FFFFFF" if bit == "1" else "#050505", "#FFFFFF", rx=8, sw=2))
        out.append(film.text(x + 38, 372, bit, 40, "#050505" if bit == "1" else "#FFFFFF", 700))
        out.append(film.text(x + 38, 442, f"p{i}", 15, MUTED, 500))
    out.append(film.text(540, 495, "bit 7 prints first. 0 = black. 1 = white.", 22, TEXT, 600))
    out.append(film.text(80, 565, "ONE ROW", 17, MUTED, 700, "start", letter_spacing="1"))
    out.append(film.text(1002, 565, "40 bytes = 320 pixels", 16, MUTED, 500, "end"))
    for i in range(40):
        x = 100 + i * 22
        out.append(film.rect(x, 595, 20, 38, "#FFFFFF" if i % 2 == 0 else "#050505", "#8A94A6", rx=2, sw=1))
    out.append(film.text(100, 660, "0xE000", 17, AMBER, 600, "start"))
    out.append(film.text(980, 660, "0xE027", 17, AMBER, 600, "end"))
    out.append(film.text(540, 698, "next row starts at 0xE028", 16, MUTED, 500))
    # Two summary panels.
    out.append(film.panel(60, 740, 470, 210, active=True, color=AMBER, title="ROW GEOMETRY"))
    for i, line in enumerate(["40 bytes per row", "200 rows", "8,000 bytes used", "last used byte 0xFF3F", "192 bytes spare"]):
        out.append(film.text(84, 820 + i * 28, line, 19, TEXT, 500, "start"))
    out.append(film.panel(550, 740, 470, 210, active=True, color=TEAL, title="TEXT ON THIS SCREEN"))
    for i, line in enumerate(["8×8 glyphs", "40 columns × 25 rows", "font table lives in ROM", "CPU copies glyph rows"]):
        out.append(film.text(574, 820 + i * 30, line, 19, TEXT, 500, "start"))
    out.append(film.text(540, 1005, "A store fills eight pixels. A single-pixel change is a read-modify-write.", 21, AMBER, 600))
    out.append(film.text(540, 1045, "No palette. No grayscale. No anti-aliasing.", 20, MUTED, 500))
    out.append(footer(2))
    return svg_page("".join(out))


PIXEL_FONT = {
    "N": ["10001", "11001", "10101", "10011", "10001", "10001", "10001"],
    "O": ["01110", "10001", "10001", "10001", "10001", "10001", "01110"],
    "V": ["10001", "10001", "10001", "10001", "10001", "01010", "00100"],
    "A": ["01110", "10001", "10001", "11111", "10001", "10001", "10001"],
    "-": ["00000", "00000", "00000", "11111", "00000", "00000", "00000"],
    "8": ["01110", "10001", "10001", "01110", "10001", "10001", "01110"],
    "R": ["11110", "10001", "10001", "11110", "10100", "10010", "10001"],
    "E": ["11111", "10000", "10000", "11110", "10000", "10000", "11111"],
    "D": ["11110", "10001", "10001", "10001", "10001", "10001", "11110"],
    "Y": ["10001", "10001", "01010", "00100", "00100", "00100", "00100"],
}


def pixel_text(x, y, text, scale, color="#FFFFFF"):
    out = []
    for i, ch in enumerate(text):
        glyph = PIXEL_FONT[ch]
        for row, line in enumerate(glyph):
            for col, bit in enumerate(line):
                if bit == "1":
                    out.append(film.rect(x + i * 6 * scale + col * scale, y + row * scale, scale, scale, color, "none", rx=0, sw=0))
    return "".join(out)


def page3():
    out = [
        film.text(540, 170, "What the monitor should look like", 46, TEXT, 700),
        film.text(540, 218, "Crisp 1-bit pixels, framed like a small computer. Debug information stays outside the glass.", 19, MUTED, 500),
    ]
    # Monitor bezel.
    out.append(film.rect(150, 270, 780, 560, "#0C1528", "#263654", rx=26, sw=3))
    out.append(film.rect(190, 320, 700, 438, "#000000", "#3A4A66", rx=8, sw=2))
    out.append(film.text(210, 306, "NOVA-8 · DISPLAY", 14, MUTED, 600, "start", letter_spacing="1"))
    out.append(film.text(210, 842, "320×200  ·  1-bit  ·  scanout 30–60 Hz", 15, MUTED, 500, "start"))
    out.append(film.rect(880, 806, 12, 12, "#F8FAFC", "none", rx=6, sw=1))
    # Screen content: black with a white border, pixel title, test bars.
    out.append(film.rect(206, 336, 668, 406, "#000000", "#FFFFFF", rx=0, sw=3))
    out.append(pixel_text(250, 380, "NOVA-8", 9))
    out.append(pixel_text(250, 485, "READY", 8))
    out.append(film.rect(250, 570, 380, 24, "#FFFFFF", "none", rx=0, sw=0))
    out.append(film.rect(250, 610, 380, 24, "#000000", "#FFFFFF", rx=0, sw=2))
    out.append(film.rect(250, 656, 380, 24, "#FFFFFF", "none", rx=0, sw=0))
    # Callouts on the right/left.
    out.append(film.text(990, 350, "canvas", 16, AMBER, 700, "end"))
    out.append(film.text(990, 378, "320×200", 15, MUTED, 500, "end"))
    out.append(film.text(990, 406, "nearest-neighbor", 15, MUTED, 500, "end"))
    out.append(film.text(80, 350, "monitor bezel", 16, AMBER, 700, "start"))
    out.append(film.text(80, 378, "debug outside", 15, MUTED, 500, "start"))
    out.append(film.text(80, 406, "the glass", 15, MUTED, 500, "start"))
    # Debug panel.
    out.append(film.panel(150, 900, 780, 170, active=True, color=BLUE, title="DEBUG · OUTSIDE THE GLASS"))
    out.append(film.text(180, 978, "A 9C   B 07   C 00", 23, TEXT, 600, "start"))
    out.append(film.text(180, 1022, "PC 0823   Z 0  S 0  C 0  V 0", 21, MUTED, 500, "start"))
    out.append(film.text(730, 978, "frame 30 Hz", 19, BLUE, 600, "start"))
    out.append(film.text(730, 1022, "not per instruction", 16, MUTED, 500, "start"))
    # Implementation strip.
    out.append(film.text(540, 1134, "BUILD ORDER", 16, MUTED, 700, letter_spacing="1"))
    out.append(film.text(540, 1180, "memory range  →  VRAM test  →  snapshot  →  canvas  →  pattern  →  8×8 font", 20, AMBER, 600))
    out.append(footer(3))
    return svg_page("".join(out))


def main():
    out = Path("/tmp/nova8-display-plan")
    out.mkdir(parents=True, exist_ok=True)
    pages = []
    for i, svg in enumerate([page1(), page2(), page3()], start=1):
        svg_path = out / f"page{i}.svg"
        pdf_path = out / f"page{i}.pdf"
        svg_path.write_text(svg)
        subprocess.run(["rsvg-convert", "-f", "pdf", "-o", str(pdf_path), str(svg_path)], check=True)
        pages.append(str(pdf_path))
    final = ROOT / "nova8-display-plan.pdf"
    subprocess.run(["pdfunite", *pages, str(final)], check=True)
    print(f"built {final} (3 pages)")


if __name__ == "__main__":
    main()
