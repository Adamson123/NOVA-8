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
