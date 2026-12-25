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

## Simple comparison explainer (4 slides)

This is the simpler version for LinkedIn/YouTube: one example throughout, one idea per slide, larger text, ~3 seconds per slide.

- `nova8-compare-simple-1.png` — CMP sets flags
- `nova8-compare-simple-2.png` — signed branches
- `nova8-compare-simple-3.png` — unsigned branches
- `nova8-compare-simple-4.png` — branch PC update
- `nova8-compare-simple-carousel.pdf` — 4-page PDF carousel
- `nova8-compare-simple-cycle.mp4` — 12 s, 1080×1350, 20 fps H.264
- `nova8-compare-simple-cycle.gif` — 12 s, 1080×1350, 15 fps GIF
- `nova8-compare-simple-cycle.webp` — 12 s, animated WebP
- `explain_comparison_simple.py` — generator

Re-render:

```bash
PYTHONDONTWRITEBYTECODE=1 python3 docs/diagrams/explain_comparison_simple.py
for n in 1 2 3 4; do
  rsvg-convert -f pdf -o /tmp/nova8-compare-simple/slide${n}.pdf \
    /tmp/nova8-compare-simple/svg/slide${n}.svg
done
pdfunite /tmp/nova8-compare-simple/slide1.pdf /tmp/nova8-compare-simple/slide2.pdf \
  /tmp/nova8-compare-simple/slide3.pdf /tmp/nova8-compare-simple/slide4.pdf \
  docs/diagrams/nova8-compare-simple-carousel.pdf
ffmpeg -y -framerate 20 -i /tmp/nova8-compare-simple/png/frame_%04d.png \
  -c:v libx264 -pix_fmt yuv420p -crf 18 -preset slow -movflags +faststart \
  docs/diagrams/nova8-compare-simple-cycle.mp4
ffmpeg -y -framerate 20 -i /tmp/nova8-compare-simple/png/frame_%04d.png \
  -vf "fps=15,scale=1080:1350:flags=lanczos,split[a][b];[a]palettegen=max_colors=128:stats_mode=diff[p];[b][p]paletteuse=dither=bayer:bayer_scale=5:diff_mode=rectangle" \
  -loop 0 docs/diagrams/nova8-compare-simple-cycle.gif
```

Posting suggestion: use the **PDF carousel** for LinkedIn (readable, swipeable) or the **MP4** for a video post; use the **GIF** for YouTube Community.

The simple explainer now spells out every opcode (e.g. `JLT` = Jump if Less Than, signed; `JB` = Jump if Below, unsigned) and shows all four flags `Z`, `C`, `S`, `V` on every slide. Relevant flags are highlighted on the signed and unsigned slides; the example state is `Z=0 C=1 S=1 V=1` for `127 − (−1)` / `127 − 255`.
