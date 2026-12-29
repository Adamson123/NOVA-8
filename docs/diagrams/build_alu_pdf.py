#!/usr/bin/env python3
"""Build a 7-page static PDF storyboard from the signed ALU film."""
from __future__ import annotations

import importlib.util
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parent
OUT = ROOT / "nova8-alu-film.pdf"
PAGES = [
    (2.4, "00-hook"),
    (4.8, "01-snapshot"),
    (8.2, "02-multiply"),
    (14.2, "03-divide"),
    (19.2, "04-flags"),
    (21.5, "05-edge"),
    (23.5, "06-end"),
]

spec = importlib.util.spec_from_file_location("alu_film", ROOT / "explain_alu_film.py")
film = importlib.util.module_from_spec(spec)
spec.loader.exec_module(film)

work = Path("/tmp/nova8-alu-pdf")
work.mkdir(parents=True, exist_ok=True)
pdfs = []
for t, name in PAGES:
    svg = work / f"{name}.svg"
    pdf = work / f"{name}.pdf"
    svg.write_text(film.render_at(t))
    subprocess.run(
        ["rsvg-convert", "-f", "pdf", "-o", str(pdf), str(svg)],
        check=True,
    )
    pdfs.append(str(pdf))

subprocess.run(["pdfunite", *pdfs, str(OUT)], check=True)
print(f"built {OUT} ({len(PAGES)} pages)")
