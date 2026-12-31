#!/usr/bin/env python3
"""Seven-page visual, step-by-step build plan for the NOVA-8 monochrome display."""
from __future__ import annotations

import importlib.util
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("display_plan", ROOT / "explain_display_plan.py")
plan = importlib.util.module_from_spec(spec)
spec.loader.exec_module(plan)

film = plan.film
TEXT, MUTED, AMBER, BLUE, TEAL, GREEN, RED, PURPLE = (
    film.TEXT, film.MUTED, film.AMBER, film.BLUE, film.TEAL, film.GREEN, film.RED, film.PURPLE)


def footer(page):
    return "".join([
        film.line(54, 1262, 1026, 1262, "#263654", 1.5, opacity=0.8),
        film.text(54, 1294, "NOVA-8 · monochrome display build steps", 14, MUTED, 500, "start"),
        film.text(1026, 1294, f"{page} / 7", 14, MUTED, 600, "end"),
    ])


def header(n, title, subtitle):
    return "".join([
        film.text(80, 146, f"STEP {n:02d} / 07", 15, AMBER, 700, "start", letter_spacing="2"),
        film.text(80, 198, title, 43, TEXT, 700, "start"),
        film.text(80, 242, subtitle, 19, MUTED, 500, "start"),
    ])


def done_panel(x, y, w, h, lines, title="DONE WHEN"):
    out = [film.panel(x, y, w, h, active=True, color=AMBER, title=title)]
    for i, line in enumerate(lines):
        out.append(film.text(x + 28, y + 88 + i * 34, "✓  " + line, 19, TEXT, 500, "start"))
    return "".join(out)


def page1():
    out = [
        header(1, "Lock the format.", "Write the contract down before you write any display behavior."),
        film.panel(60, 300, 430, 420, active=True, color=AMBER, title="THE FORMAT"),
    ]
    spec_lines = [
        "320 × 200 pixels",
        "1 bit per pixel",
        "0 = black · 1 = white",
        "bit 7 = leftmost pixel",
        "40 bytes per row",
        "200 rows",
        "8,000 bytes used",
        "192 bytes spare",
    ]
    for i, line in enumerate(spec_lines):
        out.append(film.text(84, 378 + i * 38, line, 18, TEXT, 500, "start"))
    out.append(film.panel(520, 300, 500, 420, active=True, color=BLUE, title="BIT ORDER"))
    bits = "10101010"
    for i, bit in enumerate(bits):
        x = 548 + i * 57
        out.append(film.rect(x, 380, 52, 76, "#FFFFFF" if bit == "1" else "#050505", "#FFFFFF", rx=7, sw=2))
        out.append(film.text(x + 26, 430, bit, 31, "#050505" if bit == "1" else "#FFFFFF", 700))
        out.append(film.text(x + 26, 482, f"bit {7-i}", 13, MUTED, 500))
    out.append(film.text(770, 530, "the leftmost bit prints first", 16, MUTED, 500))
    out.append(film.text(770, 564, "0 is black · 1 is white", 16, MUTED, 500))
    out.append(film.text(770, 598, "one byte = eight pixels", 16, MUTED, 500))
    out.append(done_panel(60, 760, 960, 240, [
        "the bit order is written down",
        "the row stride is fixed at 40 bytes",
        "the display base is fixed at 0xE000",
        "the last used byte is 0xFF3F",
    ]))
    out.append(footer(1))
    return plan.svg_page("".join(out))


def page2():
    out = [
        header(2, "Fix the memory range.", "The VRAM region already exists. Make the bus respect it."),
        film.text(80, 295, "THE 64 KB ADDRESS SPACE", 16, MUTED, 700, "start", letter_spacing="1"),
        film.rect(80, 330, 920, 96, "#111C33", "#2B3A57", rx=12, sw=2),
        film.rect(80, 330, 30, 96, "#263654", "#2B3A57", rx=0, sw=0),
        film.rect(110, 330, 775, 96, "#13304A", "#2B3A57", rx=0, sw=0),
        film.rect(885, 330, 115, 96, "#3A2A10", AMBER, rx=0, sw=0),
        film.text(95, 386, "ROM", 14, MUTED, 600),
        film.text(500, 386, "RAM · 0x0800–0xDFFF", 18, "#BFDBFE", 600),
        film.text(942, 386, "VRAM", 16, "#FDE68A", 700),
        film.text(80, 310, "ROM 0x0000–0x07FF", 14, MUTED, 500, "start"),
        film.text(1026, 310, "VRAM 0xE000–0xFFFF · 8 KB", 14, AMBER, 500, "end"),
        film.panel(60, 500, 450, 210, active=True, color=RED, title="THE CURRENT BUG"),
        film.text(84, 580, "The RAM-write check currently accepts", 19, TEXT, 500, "start"),
        film.text(84, 614, "every address, so a VRAM write can", 19, TEXT, 500, "start"),
        film.text(84, 648, "also touch RAM.", 19, TEXT, 500, "start"),
        film.panel(540, 500, 480, 210, active=True, color=GREEN, title="THE RULE"),
        film.text(564, 580, "RAM writes only in 0x0800–0xDFFF.", 19, TEXT, 500, "start"),
        film.text(564, 614, "VRAM writes only in 0xE000–0xFFFF.", 19, TEXT, 500, "start"),
        film.text(564, 648, "SP starts at 0xDFFF, below VRAM.", 19, TEXT, 500, "start"),
        film.panel(60, 760, 960, 240, active=True, color=AMBER, title="CHECK THESE BOUNDARIES"),
    ]
    boundaries = [
        ("0x07FF / 0x0800", "last ROM / first RAM"),
        ("0xDFFF / 0xE000", "last RAM / first VRAM"),
        ("0xFFFF", "last address"),
        ("SP 0xDFFF", "stack top"),
    ]
    for i, (addr, note) in enumerate(boundaries):
        out.append(film.text(84 + (i % 2) * 470, 850 + (i // 2) * 48, addr, 22, AMBER, 600, "start"))
        out.append(film.text(84 + (i % 2) * 470 + 245, 850 + (i // 2) * 48, note, 15, MUTED, 500, "start"))
    out.append(done_panel(60, 1040, 960, 170, [
        "VRAM writes never touch RAM",
        "boundary addresses read and write correctly",
        "the stack and framebuffer remain separate",
    ]))
    out.append(footer(2))
    return plan.svg_page("".join(out))


def page3():
    out = [
        header(3, "Add the geometry.", "One module owns the pixel-to-byte mapping."),
        film.panel(60, 300, 460, 380, active=True, color=AMBER, title="THE MAPPING"),
    ]
    mapping = [
        "pixel index = row × 320 + column",
        "byte offset = pixel index ÷ 8",
        "bit position = 7 − (column mod 8)",
        "byte address = 0xE000 + byte offset",
        "row start = 0xE000 + row × 40",
    ]
    for i, line in enumerate(mapping):
        out.append(film.text(84, 380 + i * 52, line, 18, TEXT, 500, "start"))
    out.append(film.panel(540, 300, 480, 380, active=True, color=BLUE, title="ROW MAP"))
    rows = [
        ("ROW 0", "0xE000–0xE027"),
        ("ROW 1", "0xE028–0xE04F"),
        ("ROW 2", "0xE050–0xE077"),
        ("...", "..."),
        ("ROW 199", "0xFF18–0xFF3F"),
        ("SPARE", "0xFF40–0xFFFF"),
    ]
    for i, (row, addr) in enumerate(rows):
        out.append(film.text(566, 380 + i * 44, row, 18, MUTED, 600, "start"))
        out.append(film.text(710, 380 + i * 44, addr, 19, TEXT, 500, "start"))
    out.append(film.text(540, 710, "Each row is 40 bytes. The next row is 0xE028.", 18, AMBER, 600))
    out.append(done_panel(60, 760, 960, 240, [
        "0xE000 / bit 7 is the top-left pixel",
        "0xE027 is the end of row 0",
        "0xE028 is the start of row 1",
        "0xFF3F is the last used byte",
    ]))
    out.append(footer(3))
    return plan.svg_page("".join(out))


def page4():
    out = [
        header(4, "Snapshot the frame.", "The CPU must not push the framebuffer on every instruction."),
    ]
    boxes = [
        (40, "CPU", "writes bytes", PURPLE),
        (290, "VRAM", "8 KB", AMBER),
        (540, "DISPLAY", "scans bits", TEAL),
        (790, "UI", "redraws", BLUE),
    ]
    for x, title, line, color in boxes:
        out.append(film.panel(x, 300, 210, 150, active=True, color=color, title=title))
        out.append(film.text(x + 105, 390, line, 22, color, 600))
    for x in (250, 500, 750):
        out.append(film.arrow(x, 375, x + 38, 375, MUTED, 2.5))
    out.append(film.text(540, 500, "CPU speed and display speed are different clocks.", 21, AMBER, 600))
    out.append(film.text(80, 560, "FRAME SNAPSHOTS", 16, MUTED, 700, "start", letter_spacing="1"))
    out.append(film.line(80, 620, 1000, 620, "#2B3A57", 2))
    for i in range(16):
        x = 90 + i * 58
        out.append(film.line(x, 620, x, 640, "#4B5E7A", 2))
    for i in range(4):
        x = 130 + i * 232
        out.append(film.rect(x, 590, 10, 60, TEAL, "none", rx=4, sw=0))
        out.append(film.text(x + 5, 682, f"frame {i+1}", 14, TEAL, 600))
    out.append(film.text(540, 735, "copy 8,000 bytes at 30 Hz — not every 2 ms CPU step", 20, MUTED, 500))
    out.append(film.panel(60, 780, 450, 170, active=True, color=RED, title="DON'T"))
    out.append(film.text(84, 858, "Copy the framebuffer on every CPU tick.", 18, TEXT, 500, "start"))
    out.append(film.panel(540, 780, 480, 170, active=True, color=GREEN, title="DO"))
    out.append(film.text(564, 858, "Send a frame snapshot at display rate.", 18, TEXT, 500, "start"))
    out.append(done_panel(60, 1000, 960, 190, [
        "CPU steps stay fast and unblocked",
        "the UI redraws only when a new frame arrives",
        "the snapshot cadence is 30 Hz",
    ]))
    out.append(footer(4))
    return plan.svg_page("".join(out))


def page5():
    out = [
        header(5, "Build the monitor.", "One canvas. Crisp 1-bit pixels. Debug information outside the glass."),
    ]
    out.append(film.rect(150, 270, 780, 560, "#0C1528", "#263654", rx=26, sw=3))
    out.append(film.rect(190, 320, 700, 438, "#000000", "#3A4A66", rx=8, sw=2))
    out.append(film.text(210, 306, "NOVA-8 · DISPLAY", 14, MUTED, 600, "start", letter_spacing="1"))
    out.append(film.text(210, 842, "320×200  ·  1-bit  ·  scanout 30–60 Hz", 15, MUTED, 500, "start"))
    out.append(film.rect(880, 806, 12, 12, "#F8FAFC", "none", rx=6, sw=1))
    out.append(film.rect(206, 336, 668, 406, "#000000", "#FFFFFF", rx=0, sw=3))
    out.append(plan.pixel_text(250, 380, "NOVA-8", 9))
    out.append(plan.pixel_text(250, 485, "READY", 8))
    out.append(film.rect(250, 570, 380, 24, "#FFFFFF", "none", rx=0, sw=0))
    out.append(film.rect(250, 610, 380, 24, "#000000", "#FFFFFF", rx=0, sw=2))
    out.append(film.rect(250, 656, 380, 24, "#FFFFFF", "none", rx=0, sw=0))
    out.append(film.text(990, 350, "canvas", 16, AMBER, 700, "end"))
    out.append(film.text(990, 378, "320×200", 15, MUTED, 500, "end"))
    out.append(film.text(990, 406, "nearest-neighbor", 15, MUTED, 500, "end"))
    out.append(film.text(80, 350, "monitor bezel", 16, AMBER, 700, "start"))
    out.append(film.text(80, 378, "debug outside", 15, MUTED, 500, "start"))
    out.append(film.text(80, 406, "the glass", 15, MUTED, 500, "start"))
    out.append(done_panel(150, 900, 780, 180, [
        "the screen is one canvas, not DOM text",
        "scaling is nearest-neighbor and integer",
        "registers and flags stay outside the glass",
    ]))
    out.append(footer(5))
    return plan.svg_page("".join(out))


def pattern_card(x, y, label, fill):
    out = [
        film.rect(x, y, 300, 188, "#000000", "#FFFFFF", rx=6, sw=2),
    ]
    if fill == "checker":
        out.append(film.rect(x + 6, y + 6, 288, 176, "url(#checker)", "none", rx=0, sw=0))
    elif fill == "white":
        out.append(film.rect(x + 6, y + 6, 288, 176, "#FFFFFF", "none", rx=0, sw=0))
    elif fill == "black":
        pass
    elif fill == "border":
        out.append(film.rect(x + 18, y + 18, 264, 152, "none", "#FFFFFF", rx=0, sw=8))
    elif fill == "vertical":
        for i in range(18):
            if i % 2 == 0:
                out.append(film.rect(x + 6 + i * 16, y + 6, 16, 176, "#FFFFFF", "none", rx=0, sw=0))
    elif fill == "horizontal":
        for i in range(11):
            if i % 2 == 0:
                out.append(film.rect(x + 6, y + 6 + i * 16, 288, 16, "#FFFFFF", "none", rx=0, sw=0))
    out.append(film.text(x + 150, y + 226, label, 17, MUTED, 600))
    return "".join(out)


def page6():
    out = [
        header(6, "Paint, then test.", "Start with patterns that expose bit-order and row-order bugs."),
    ]
    cards = [
        (60, 300, "BLACK", "black"),
        (390, 300, "WHITE", "white"),
        (720, 300, "ALT BITS", "vertical"),
        (60, 590, "BARS", "horizontal"),
        (390, 590, "CHECKER", "checker"),
        (720, 590, "BORDER", "border"),
    ]
    for x, y, label, fill in cards:
        out.append(pattern_card(x, y, label, fill))
    out.append(film.text(540, 860, "A byte store fills eight pixels. A single-pixel change is read-modify-write.", 20, AMBER, 600))
    out.append(film.text(540, 900, "Inspect VRAM and the canvas together; a mismatch is a mapping bug.", 19, MUTED, 500))
    out.append(done_panel(60, 980, 960, 210, [
        "black and white fill the whole frame",
        "alternating bits and bars expose bit order",
        "row 1 lands at 0xE028, not 0xE020",
    ]))
    out.append(footer(6))
    return plan.svg_page("".join(out))


def page7():
    out = [
        header(7, "Add text, then verify.", "8×8 glyphs in ROM. 40 columns × 25 rows. No hardware text mode."),
    ]
    # 8x8 glyph.
    out.append(film.panel(60, 300, 430, 430, active=True, color=TEAL, title="ONE 8×8 GLYPH"))
    glyph = [
        "00111100", "01000010", "10000001", "10000001",
        "11111111", "10000001", "10000001", "10000001",
    ]
    for r, row in enumerate(glyph):
        for c, bit in enumerate(row):
            x = 110 + c * 42
            y = 365 + r * 39
            out.append(film.rect(x, y, 36, 34, "#FFFFFF" if bit == "1" else "#050505", "#8A94A6", rx=3, sw=1))
            if bit == "1":
                out.append(film.text(x + 18, y + 25, "1", 17, "#050505", 700))
    out.append(film.text(84, 710, "8 rows · 8 bytes per glyph", 16, MUTED, 500, "start"))
    # Text grid.
    out.append(film.panel(520, 300, 500, 430, active=True, color=BLUE, title="TEXT GRID"))
    for c in range(41):
        x = 570 + c * 10
        out.append(film.line(x, 370, x, 570, "#2B3A57", 1))
    for r in range(26):
        y = 370 + r * 8
        out.append(film.line(570, y, 970, y, "#2B3A57", 1))
    out.append(film.rect(570 + 4 * 10, 370 + 3 * 8, 30, 24, "none", AMBER, rx=0, sw=2))
    out.append(film.text(544, 650, "40 columns × 25 rows", 19, TEXT, 600, "start"))
    out.append(film.text(544, 690, "cell address = 0xE000 + row × 40 + column", 17, MUTED, 500, "start"))
    out.append(film.panel(60, 760, 470, 170, active=True, color=AMBER, title="FONT TABLE"))
    out.append(film.text(84, 838, "96 printable glyphs × 8 bytes", 19, TEXT, 500, "start"))
    out.append(film.text(84, 874, "≈ 768 bytes, stored in ROM", 19, MUTED, 500, "start"))
    out.append(film.panel(560, 760, 460, 170, active=True, color=GREEN, title="NO HARDWARE TEXT MODE"))
    out.append(film.text(584, 838, "The CPU copies the 8 rows", 19, TEXT, 500, "start"))
    out.append(film.text(584, 874, "into VRAM.", 19, TEXT, 500, "start"))
    out.append(done_panel(60, 970, 960, 220, [
        "NOVA-8 fits the 40×25 grid",
        "all bit-7 and row-stride tests pass",
        "the display runs at 30 Hz with no UI stalls",
        "the final screen is black-and-white only",
    ]))
    out.append(footer(7))
    return plan.svg_page("".join(out))


def main():
    out = Path("/tmp/nova8-display-steps")
    out.mkdir(parents=True, exist_ok=True)
    pages = []
    for i, svg in enumerate([page1(), page2(), page3(), page4(), page5(), page6(), page7()], start=1):
        svg_path = out / f"page{i}.svg"
        pdf_path = out / f"page{i}.pdf"
        svg_path.write_text(svg)
        subprocess.run(["rsvg-convert", "-f", "pdf", "-o", str(pdf_path), str(svg_path)], check=True)
        pages.append(str(pdf_path))
    final = ROOT / "nova8-display-steps.pdf"
    subprocess.run(["pdfunite", *pages, str(final)], check=True)
    print(f"built {final} (7 pages)")


if __name__ == "__main__":
    main()
