#!/usr/bin/env python3
"""Build the 2-page LinkedIn reference PDF for the signed/unsigned ALU feature."""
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
BLUE, TEAL, GREEN, RED = film.BLUE, film.TEAL, film.GREEN, film.RED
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
        '</defs>',
        film.background(),
        film.brand(),
        body,
        '</svg>',
    ])


def footer(page):
    return "".join([
        film.line(54, 1262, 1026, 1262, "#263654", 1.5, opacity=0.8),
        film.text(54, 1294, "NOVA-8 · signed & unsigned ALU", 14, MUTED, 500, "start"),
        film.text(1026, 1294, f"{page} / 2", 14, MUTED, 600, "end"),
    ])


def result_card(x, y, title, color, expr, result, flags):
    out = [
        film.panel(x, y, 470, 260, active=True, color=color, title=title),
        film.text(x + 24, y + 94, expr, 25, TEXT, 600, "start"),
        film.text(x + 24, y + 146, result, 27, color, 700, "start"),
        film.flag_row(x + 24, y + 170, 422, flags),
    ]
    return "".join(out)


def page1():
    out = [
        film.text(540, 178, "Same bits. Different number.", 51, TEXT, 700),
        film.text(540, 228, "A = 0x9C. The opcode chooses how the ALU reads it.", 22, MUTED, 500),
        film.panel(80, 270, 920, 150, active=True, color=AMBER, title="INPUT SNAPSHOT"),
    ]
    # A and B boxes.
    for i, (label, value, color) in enumerate([("A", "0x9C", AMBER), ("B", "0x07", BLUE)]):
        bx = 104 + i * 280
        out.append(film.rect(bx, 316, 250, 78, "#101B33", "#2B3A57", rx=10, sw=2))
        out.append(film.text(bx + 18, 340, label, 15, MUTED, 600, "start"))
        out.append(film.text(bx + 18, 376, value, 28, color, 700, "start"))
    # Interpretation strip.
    out.append(film.text(700, 340, "unsigned: 0x9C = 156", 22, BLUE, 700, "start"))
    out.append(film.text(700, 378, "signed i8: 0x9C = -100", 22, TEAL, 700, "start"))
    # Row banners.
    out.append(film.text(80, 456, "MULTIPLY", 17, MUTED, 700, "start", letter_spacing="2"))
    out.append(film.text(80, 786, "DIVIDE", 17, MUTED, 700, "start", letter_spacing="2"))
    # Multiply cards.
    out.append(result_card(60, 480, "MUL · UNSIGNED", BLUE,
                           "156 × 7 = 1092 = 0x0444", "B = 0x04 · A = 0x44", [0, 0, 1, 0]))
    out.append(result_card(550, 480, "IMUL · SIGNED", TEAL,
                           "-100 × 7 = -700 = 0xFD44", "B = 0xFD · A = 0x44", [0, 0, 0, 1]))
    # Divide cards.
    out.append(result_card(60, 810, "DIV · UNSIGNED", BLUE,
                           "156 ÷ 7 = 22 r 2", "A = 0x16 · B = 0x02", [0, 0, 0, 0]))
    out.append(result_card(550, 810, "IDIV · SIGNED", TEAL,
                           "-100 ÷ 7 = -14 r -2", "A = 0xF2 · B = 0xFE", [0, 1, 0, 0]))
    out.append(film.text(540, 1110, "MUL/IMUL write B:A (B = high, A = low). DIV/IDIV write A = quotient, B = remainder.", 19, MUTED, 500))
    out.append(film.text(540, 1150, "Both divisions truncate toward zero; for IDIV, remainder keeps the sign of A.", 19, MUTED, 500))
    out.append(film.text(540, 1190, "The opcode chooses the interpretation; no signed/unsigned mode switch.", 19, AMBER, 600))
    out.append(footer(1))
    return svg_page("".join(out))


def table_row(y, operation, z, s, c, v, shade=False):
    out = []
    if shade:
        out.append(film.rect(76, y - 26, 928, 46, "#111C33", "none", rx=6, sw=1, opacity=0.65))
    out.append(film.text(90, y + 4, operation, 18, TEXT, 600, "start"))
    out.append(film.text(320, y + 4, z, 17, TEXT, 500, "start"))
    out.append(film.text(455, y + 4, s, 17, TEXT, 500, "start"))
    out.append(film.text(590, y + 4, c, 17, TEXT, 500, "start"))
    out.append(film.text(790, y + 4, v, 17, TEXT, 500, "start"))
    return "".join(out)


def page2():
    out = [
        film.text(540, 178, "The flag contract", 51, TEXT, 700),
        film.text(540, 228, "Every ALU operation writes Z, S, C, V. No stale flags.", 22, MUTED, 500),
        film.panel(60, 270, 960, 640, active=True, color=AMBER, title="FLAG TABLE"),
        film.text(90, 330, "Operation", 15, MUTED, 700, "start", letter_spacing="1"),
        film.text(320, 330, "Z", 18, GREEN, 700, "start"),
        film.text(455, 330, "S", 18, AMBER, 700, "start"),
        film.text(590, 330, "C", 18, BLUE, 700, "start"),
        film.text(790, 330, "V", 18, RED, 700, "start"),
    ]
    rows = [
        ("ADD", "result", "result", "carry", "signed overflow"),
        ("SUB", "result", "result", "borrow", "signed overflow"),
        ("INC", "result", "result", "wrap from 0xFF", "A=0x7F→0x80"),
        ("DEC", "result", "result", "borrow from 0x00", "A=0x80→0x7F"),
        ("CMP", "A−B", "A−B", "borrow", "signed overflow"),
        ("AND/OR/XOR/NOT", "result", "result", "0", "0"),
        ("MUL", "low A", "low A", "high B != 0", "0"),
        ("IMUL", "low A", "low A", "0", "outside i8"),
        ("DIV", "quotient A", "quotient A", "0", "0 (div0=1)"),
        ("IDIV", "quotient A", "quotient A", "0", "overflow (div0=1)"),
    ]
    for i, row in enumerate(rows):
        out.append(table_row(382 + i * 48, *row, shade=i % 2 == 0))
    out.append(film.text(540, 952, "Canonical result: A (CMP: A−B; MUL/IMUL: low byte A; DIV/IDIV: quotient A).", 19, MUTED, 500))
    out.append(film.text(540, 990, "Z = (canonical result == 0); S = bit 7 of the canonical result.", 19, MUTED, 500))
    out.append(film.text(540, 1028, "C = carry/borrow/wrap; MUL: high byte B != 0; logic/DIV/IDIV: 0.", 19, MUTED, 500))
    out.append(film.text(540, 1070, "Every ALU operation writes all four flags.", 26, TEXT, 700))
    out.append(film.text(540, 1108, "V = signed overflow; MUL: 0; IMUL: outside i8; DIV: 0 except div0=1; IDIV: overflow or div0=1.", 19, MUTED, 500))
    out.append(film.text(540, 1148, "DIV/IDIV by zero: A/B unchanged; V=1, C=0; Z/S from A. IDIV i8::MIN / -1: V=1.", 18, RED, 600))
    out.append(footer(2))
    return svg_page("".join(out))


def main():
    out = Path("/tmp/nova8-alu-cheatsheet")
    out.mkdir(parents=True, exist_ok=True)
    pages = []
    for i, svg in enumerate([page1(), page2()], start=1):
        svg_path = out / f"page{i}.svg"
        pdf_path = out / f"page{i}.pdf"
        svg_path.write_text(svg)
        subprocess.run(["rsvg-convert", "-f", "pdf", "-o", str(pdf_path), str(svg_path)], check=True)
        pages.append(str(pdf_path))
    final = ROOT / "nova8-alu-cheatsheet.pdf"
    subprocess.run(["pdfunite", *pages, str(final)], check=True)
    print(f"built {final} (2 pages)")


if __name__ == "__main__":
    main()
