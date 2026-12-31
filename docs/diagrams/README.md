# NOVA-8 diagrams

## Files

- `nova8-architecture.d2` — D2 source for the static architecture diagram
- `nova8-architecture.svg` / `.png` — rendered static diagram
- `animate_nova8.py` — generates the 4:5 instruction-cycle animation frames (SVG → PNG)
- `nova8-cycle.mp4` — 6 s, 1080×1350, 20 fps H.264 video (best for LinkedIn video)
- `nova8-cycle.gif` — 6 s, 1080×1350, 15 fps GIF (YouTube Community image post)
- `nova8-cycle.webp` — 6 s, 1080×1350, animated WebP (web-friendly version)

## Re-render

Static diagram:

```bash
d2 --layout elk docs/diagrams/nova8-architecture.d2 docs/diagrams/nova8-architecture.svg
rsvg-convert -w 3000 docs/diagrams/nova8-architecture.svg -o docs/diagrams/nova8-architecture.png
```

Animation (requires `rsvg-convert` and `ffmpeg`):

```bash
python3 docs/diagrams/animate_nova8.py
ffmpeg -y -framerate 20 -i /tmp/nova8-anim/png/frame_%04d.png \
  -c:v libx264 -pix_fmt yuv420p -crf 18 -preset slow -movflags +faststart \
  docs/diagrams/nova8-cycle.mp4
ffmpeg -y -framerate 20 -i /tmp/nova8-anim/png/frame_%04d.png \
  -vf "fps=15,scale=1080:1350:flags=lanczos,split[a][b];[a]palettegen=max_colors=128:stats_mode=diff[p];[b][p]paletteuse=dither=bayer:bayer_scale=5:diff_mode=rectangle" \
  -loop 0 docs/diagrams/nova8-cycle.gif
ffmpeg -y -framerate 20 -i /tmp/nova8-anim/png/frame_%04d.png \
  -c:v libwebp_anim -loop 0 -q:v 80 -compression_level 6 \
  docs/diagrams/nova8-cycle.webp
```

## Posting notes

- YouTube Community: upload the GIF as an image/GIF post. YouTube serves animated GIFs as animated WebP.
- LinkedIn: use the MP4 for a motion/video post (smoother, higher quality). LinkedIn also accepts GIFs, but the frame/pixel limits can make a 1080×1350 GIF too large; MP4 is safer.
- The GIF is 90 frames at 15 fps; the WebP and MP4 are 120 frames at 20 fps.
- The animation shows Overview → Fetch → Decode → Execute → Interrupt, looping back to overview.
- The repo is private; if you link to it in a public post, make the repo or a hosted diagram page public first.

## CMP + conditional branches explainer

Files:

- `nova8-compare-overview.png` / `.svg` — 4:5 infographic for the signed/unsigned comparison and branch feature
- `nova8-compare-cycle.mp4` — 8.4 s, 1080×1350, 20 fps H.264 video
- `nova8-compare-cycle.gif` — 8.4 s, 1080×1350, 15 fps GIF
- `nova8-compare-cycle.webp` — 8.4 s, 1080×1350, animated WebP
- `explain_comparison.py` — generator for the frames above

Re-render:

```bash
PYTHONDONTWRITEBYTECODE=1 python3 docs/diagrams/explain_comparison.py
ffmpeg -y -framerate 20 -i /tmp/nova8-compare-anim/png/frame_%04d.png \
  -c:v libx264 -pix_fmt yuv420p -crf 18 -preset slow -movflags +faststart \
  docs/diagrams/nova8-compare-cycle.mp4
ffmpeg -y -framerate 20 -i /tmp/nova8-compare-anim/png/frame_%04d.png \
  -vf "fps=15,scale=1080:1350:flags=lanczos,split[a][b];[a]palettegen=max_colors=128:stats_mode=diff[p];[b][p]paletteuse=dither=bayer:bayer_scale=5:diff_mode=rectangle" \
  -loop 0 docs/diagrams/nova8-compare-cycle.gif
ffmpeg -y -framerate 20 -i /tmp/nova8-compare-anim/png/frame_%04d.png \
  -c:v libwebp_anim -loop 0 -q:v 80 -compression_level 6 \
  docs/diagrams/nova8-compare-cycle.webp
```

The animation highlights CMP flag generation, the signed and unsigned branch tables, the `127 vs −1` example, and the conditional PC-load micro-ops.

## Simple comparison explainer (5 slides, hook first)

This is the simpler version for LinkedIn/YouTube: one example throughout, one idea per slide, larger text. All five slides animate for 3 seconds and then hold for 2 seconds (5 s each).

- `nova8-compare-simple-1.png` — hook: same CMP, two answers (`127 > −1` signed, `127 < 255` unsigned)
- `nova8-compare-simple-2.png` — CMP = Compare (A − B), sets flags
- `nova8-compare-simple-3.png` — signed branches with full opcode names
- `nova8-compare-simple-4.png` — unsigned branches with full opcode names
- `nova8-compare-simple-5.png` — branch PC update
- `nova8-compare-simple-carousel.pdf` — 5-page PDF carousel
- `nova8-compare-simple-cycle.mp4` — 25 s, 1080×1350, 20 fps H.264
- `nova8-compare-simple-cycle.gif` — 25 s, 1080×1350, 15 fps GIF
- `nova8-compare-simple-cycle.webp` — 25 s, animated WebP
- `explain_comparison_simple.py` — generator

Re-render:

```bash
PYTHONDONTWRITEBYTECODE=1 python3 docs/diagrams/explain_comparison_simple.py
for n in 1 2 3 4 5; do
  rsvg-convert -f pdf -o /tmp/nova8-compare-simple/slide${n}.pdf \
    /tmp/nova8-compare-simple/svg/slide${n}.svg
done
pdfunite /tmp/nova8-compare-simple/slide1.pdf /tmp/nova8-compare-simple/slide2.pdf \
  /tmp/nova8-compare-simple/slide3.pdf /tmp/nova8-compare-simple/slide4.pdf \
  /tmp/nova8-compare-simple/slide5.pdf \
  docs/diagrams/nova8-compare-simple-carousel.pdf
ffmpeg -y -framerate 20 -i /tmp/nova8-compare-simple/png/frame_%04d.png \
  -c:v libx264 -pix_fmt yuv420p -crf 18 -preset slow -movflags +faststart \
  docs/diagrams/nova8-compare-simple-cycle.mp4
ffmpeg -y -framerate 20 -i /tmp/nova8-compare-simple/png/frame_%04d.png \
  -vf "fps=15,scale=1080:1350:flags=lanczos,split[a][b];[a]palettegen=max_colors=128:stats_mode=diff[p];[b][p]paletteuse=dither=bayer:bayer_scale=5:diff_mode=rectangle" \
  -loop 0 docs/diagrams/nova8-compare-simple-cycle.gif
```

Posting suggestion: use the **MP4** as the primary LinkedIn video (hook first, autoplay), with the **PDF carousel** as a companion/repurpose post; use the **GIF** for YouTube Community.

The simple explainer spells out every opcode (e.g. `JLT` = Jump if Less Than, signed; `JB` = Jump if Below, unsigned) and shows all four flags `Z`, `C`, `S`, `V` on every slide. Relevant flags are highlighted on the signed and unsigned slides; the example state is `Z=0 C=1 S=1 V=1` for `127 − (−1)` / `127 − 255`.

## LinkedIn project-progress format (chosen standard)

For future project-progress posts, use the same 5-slide 4:5 structure:

1. **Hook** — the surprising result or before/after.
2. **What changed** — the feature, commit, or build step.
3. **How it works** — one diagram or rule.
4. **Example/result** — actual values, output, or measurement.
5. **Takeaway / next step** — what you learned and what comes next.

Export as:

- **MP4 (primary)** — native LinkedIn video, 4:5, 15–30 s, hook in the first 2 seconds, muted autoplay.
- **PDF carousel (companion)** — same slides, for saves/dwell time and people who want to read at their own pace.
- **GIF** — YouTube Community post.

Keep external links out of the post body; put them in the first comment. Make the repo or a hosted diagram page public if you want people to click through.

Every slide animates for 3 seconds and then holds its final state for 2 seconds (5 s each). The hook animates the **Signed** and **Unsigned** answers, the flag flash, and the takeaway. The CMP slide reveals the diagram, flags, definitions, and takeaway. The signed/unsigned slides reveal the flags, rows, and conclusion. The PC slide reveals the flags, flow, true/false branches, and takeaway. Static PDF/PNGs show the final states.

The simple explainer uses Lucide icons (ISC-licensed, stored under `docs/diagrams/icons/`): `lightbulb` for the hook, `scale` for CMP, `calculator` for ALU, `flag` for flags, `git-branch` for branch tables, and `split` for the PC-update flow.

## Interrupt explainer (5 slides)

Files:

- `nova8-interrupt-simple-1.png` — hook: an interrupt is a detour (main → handler → resume)
- `nova8-interrupt-simple-2.png` — timer (IRQ0) and disk (IRQ1) raise an IRQ
- `nova8-interrupt-simple-3.png` — controller: IRR pending, IMR mask, ISR in service; CPU accepts only between instructions
- `nova8-interrupt-simple-4.png` — push PC, read the vector table at `0x0800`, load the handler address
- `nova8-interrupt-simple-5.png` — `RET` pops the saved PC; main resumes
- `nova8-interrupt-simple-carousel.pdf` — 5-page PDF carousel
- `nova8-interrupt-simple-cycle.mp4` — 25 s, 1080×1350, 20 fps H.264
- `nova8-interrupt-simple-cycle.gif` — 25 s, 1080×1350, 15 fps GIF
- `nova8-interrupt-simple-cycle.webp` — 25 s, animated WebP
- `explain_interrupts_simple.py` — generator

All five slides animate for 3 seconds, then hold their final state for 2 seconds (5 s each, 25 s total).

Re-render:

```bash
PYTHONDONTWRITEBYTECODE=1 python3 docs/diagrams/explain_interrupts_simple.py
for n in 1 2 3 4 5; do
  cp /tmp/nova8-interrupt-simple/png/slide${n}.png \
    docs/diagrams/nova8-interrupt-simple-${n}.png
  rsvg-convert -f pdf -o /tmp/nova8-interrupt-simple/slide${n}.pdf \
    /tmp/nova8-interrupt-simple/svg/slide${n}.svg
done
pdfunite /tmp/nova8-interrupt-simple/slide1.pdf /tmp/nova8-interrupt-simple/slide2.pdf \
  /tmp/nova8-interrupt-simple/slide3.pdf /tmp/nova8-interrupt-simple/slide4.pdf \
  /tmp/nova8-interrupt-simple/slide5.pdf \
  docs/diagrams/nova8-interrupt-simple-carousel.pdf
ffmpeg -y -framerate 20 -i /tmp/nova8-interrupt-simple/png/frame_%04d.png \
  -c:v libx264 -pix_fmt yuv420p -crf 18 -preset slow -movflags +faststart \
  docs/diagrams/nova8-interrupt-simple-cycle.mp4
ffmpeg -y -framerate 20 -i /tmp/nova8-interrupt-simple/png/frame_%04d.png \
  -vf "fps=15,scale=1080:1350:flags=lanczos,split[a][b];[a]palettegen=max_colors=128:stats_mode=diff[p];[b][p]paletteuse=dither=bayer:bayer_scale=5:diff_mode=rectangle" \
  -loop 0 docs/diagrams/nova8-interrupt-simple-cycle.gif
```

The example uses main PC `0x0823`, timer interrupt `IRQ0`, a vector-table entry at `0x0800`/`0x0801`, and handler `0x0851`. It also makes the key limitation explicit: hardware saves the PC only; the handler must preserve `A/B/C` and the flags.

The two IRQ lines currently wired in `Computer::listen_for_irqs` are timer (`IRQ0`) and disk (`IRQ1`); the keyboard IRQ line is commented out.

Icons: `bell-ring`, `timer`, `hard-drive`, `workflow`, `cpu`, `save`, `layers`, `route`, and `rotate-ccw` (Lucide, ISC, stored under `docs/diagrams/icons/`).

## Single-scene interrupt loop (no pages)

The interrupt idea also works as one continuous 15-second loop, with no slide cuts:

- `nova8-interrupt-loop.mp4` — 15 s, 1080×1350, 20 fps H.264
- `nova8-interrupt-loop.gif` — 15 s GIF
- `nova8-interrupt-loop.webp` — 15 s animated WebP
- `nova8-interrupt-loop-poster.png` / `.svg` — static poster frame

A moving token travels around the detour ring:

**main 0x0823 → IRQ controller → save PC → vector table → handler → RET → main 0x0823**

Each panel glows when active, and the CPU panel shows the live `PC` and `SP` values. The loop has no page transitions; the 5-page carousel remains available for people who want to read at their own pace.

Re-render:

```bash
PYTHONDONTWRITEBYTECODE=1 python3 docs/diagrams/explain_interrupts_loop.py
ffmpeg -y -framerate 20 -i /tmp/nova8-interrupt-loop/png/frame_%04d.png \
  -c:v libx264 -pix_fmt yuv420p -crf 18 -preset slow -movflags +faststart \
  docs/diagrams/nova8-interrupt-loop.mp4
ffmpeg -y -framerate 20 -i /tmp/nova8-interrupt-loop/png/frame_%04d.png \
  -vf "fps=15,scale=1080:1350:flags=lanczos,split[a][b];[a]palettegen=max_colors=128:stats_mode=diff[p];[b][p]paletteuse=dither=bayer:bayer_scale=5:diff_mode=rectangle" \
  -loop 0 docs/diagrams/nova8-interrupt-loop.gif
```

## ByteByteGo-style interrupt infographic

This is the redesigned, higher-polish version of the interrupt visual: one dense 7-row **Hardware vs Handler** infographic, not a page carousel. It uses Poppins, thick pastel cards, numbered step circles, custom illustrations, the example `PC 0x0823`, `IRQ0`, vector entry `0x0800` and handler `0x0851`.

- `nova8-interrupt-infographic.png` — 1324×1600 static poster
- `nova8-interrupt-infographic-linkedin.png` — 1080×1350 padded 4:5 version
- `nova8-interrupt-infographic.svg` — vector poster
- `nova8-interrupt-infographic.gif` — 14 s subtle loop (cursor moves down the 7 steps, active row glows, IRQ pulse)
- `nova8-interrupt-infographic.mp4` — 14 s MP4
- `nova8-interrupt-infographic.webp` — animated WebP (720×870, 10 fps web version)
- `explain_interrupts_infographic.py` — generator
- `explain_interrupts_simple.py`, `explain_interrupts_loop.py` — earlier page/single-scene versions, kept for reference

The loop is intentionally subtle: no page cuts. The pointer and yellow glow guide the eye down the Hardware/Handler rows while the IRQ pulse animates in row 1.

Fonts: **Poppins** (SIL OFL) is stored in `docs/diagrams/fonts/`. Install before re-rendering:

```bash
cp docs/diagrams/fonts/*.ttf ~/.local/share/fonts/
fc-cache -f
PYTHONDONTWRITEBYTECODE=1 python3 docs/diagrams/explain_interrupts_infographic.py
ffmpeg -y -framerate 20 -i /tmp/nova8-interrupt-infographic/png/frame_%04d.png \
  -c:v libx264 -pix_fmt yuv420p -crf 18 -preset slow -movflags +faststart \
  docs/diagrams/nova8-interrupt-infographic.mp4
ffmpeg -y -framerate 20 -i /tmp/nova8-interrupt-infographic/png/frame_%04d.png \
  -vf "fps=15,scale=1324:1600:flags=lanczos,split[a][b];[a]palettegen=max_colors=160:stats_mode=diff[p];[b][p]paletteuse=dither=bayer:bayer_scale=5:diff_mode=rectangle" \
  -loop 0 docs/diagrams/nova8-interrupt-infographic.gif
```

Icons: Lucide (ISC) plus Icons8 Flat Color Icons (MIT / Good Boy) — see `docs/diagrams/icons/color/README.md`.

### Two-page PDF with exact explanation

- `nova8-interrupt-infographic.pdf` — page 1 is the infographic, page 2 is the exact step-by-step explanation
- `nova8-interrupt-explained-page.png` — page 2 as an image
- `build_interrupt_pdf.py` — builds the 2-page PDF from the infographic static page + explanation page

After the Codex review, the infographic controller chips were corrected: the selected state is now `IRR bit 0 = 0`, `IMR bit 0 = 0`, `ISR = IRQ0`, not `IRR 1 / ISR 0`. The handler-save captions are conditional on handler code. The 2-page PDF was rebuilt from the corrected page 1.

The captions on the infographic were also made concrete: they now name the exact registers, addresses, and values (`IRR bit 0`, `IMR bit 0`, `ISR = IRQ0`, `int_req`, `int_ack`, `0xDFFE`, `0xDFFD`, `0x0800`, `0x51`, `0x08`, `0x0851`). The second page expands each of the seven steps without vague labels.

## Cinematic interrupt film (new primary visual)

This follows the master prompt and production brief for the LinkedIn series: 4:5, 1080×1350, 30 fps, 18 s, dark engineering-documentary styling.

- `nova8-interrupt-film.mp4` — primary 18 s MP4
- `nova8-interrupt-film.gif` — 15 fps loop
- `nova8-interrupt-film-poster.png` / `.svg` / `.pdf` — key frame from the controller close-up
- `explain_interrupts_film.py` — generator
- `nova8-interrupt-film-brief.md` — hooks, central message, storyboard, timing, motion and accuracy notes

Story: **A timer fires → the CPU finishes the instruction → save PC → vector → handler → RET → back to main.**

Production-brief corrections: the controller state is no longer frozen at `IRR 1 / ISR 0`; it now progresses through pending → selected → instruction-complete → ISR-clear. Status/timeline text was enlarged after the latest phone-readability review; the film remains silent. The stack shows `SP` changing at each push/pop, the main loop is the actual `JMP 0x0823`, and the handler-save statement is conditional on handler code.

## Signed/unsigned ALU film (24 s)

This follows the latest feature addition: `IMUL`, `IDIV`, and a consistent all-flags ALU contract.

- `nova8-alu-film.mp4` — primary 24 s MP4
- `nova8-alu-film.gif` — 15 fps loop
- `nova8-alu-film.pdf` — 7-page static storyboard PDF
- `nova8-alu-cheatsheet.pdf` — public 2-page reference PDF: examples + flag contract
- `nova8-alu-film-poster.png` / `.svg` / `.pdf` — multiply comparison poster
- `explain_alu_film.py` — generator
- `build_alu_pdf.py` — builds the 7-page storyboard PDF
- `explain_alu_cheatsheet.py` — builds the public 2-page reference PDF
- `nova8-alu-film-brief.md` — exact examples, flags, storyboard, and accuracy notes

Story: **Same snapshot → unsigned/signed multiply → fresh snapshot → unsigned/signed divide → flags → divide-by-zero edge case.**

The 7-page PDF mirrors the six beats plus the end card. The film uses the current algorithm’s examples: `A = 0x9C`, `B = 0x07`; `MUL`/`IMUL` write `B:A`; `DIV`/`IDIV` write quotient A and remainder B. It is silent, with the full explanation on screen.

## Monochrome display plan (3-page visual guide)

- `nova8-display-plan.pdf` — 3-page visual plan for the 320×200, 1-bit display
- `explain_display_plan.py` — generator

Pages: pipeline and memory map; 1-bit byte/row layout; monitor and debug layout.

## Monochrome display build steps (7-page visual sequence)

- `nova8-display-steps.pdf` — 7-page step-by-step visual build guide
- `explain_display_steps.py` — generator

Steps: lock the format → fix memory range → add geometry → snapshot the frame → build the monitor → paint/test → add text and verify.
