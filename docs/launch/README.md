# Launch kit

Assets for launching Caliper publicly and telling the engineering story
honestly. Review deliverables — not wired into the build or the site.

| File | What it is |
|---|---|
| [`show-hn.md`](show-hn.md) | Launch post draft (Show HN / r/3Dprinting / r/rust / blog). One-line pitch, headline variants, a concrete worked demo with real `.cad` output, and an explicit "what it's NOT". |
| [`engineering.md`](engineering.md) | "The hard problems we solved" — a senior-reviewer-grade write-up of the exact-integer 2D booleans, BSP 3D CSG, the involute-gear ±π branch-cut bug our manifold-guard caught, parallel-transport sweep frames, and the LM constraint solver. Cites real files/lines. |
| [`social-card.svg`](social-card.svg) | GitHub social-preview card, 1280×640, source. Reuses the site's brand (dark bg, gold `#e8b765`, teal `#6fd3c6`, the caliper mark). |
| `social-card.png` | Rasterized 1280×640 PNG, ready to upload. |

## Setting the GitHub social preview

Upload `social-card.png` at **Settings → General → Social preview** on
`calipercad/caliper`. GitHub wants a 1280×640 PNG/JPG (that's exactly this size).

## Re-exporting the PNG

The PNG is generated from the SVG. Any of these reproduce it:

```sh
# librsvg (used to produce the committed PNG)
rsvg-convert -w 1280 -h 640 social-card.svg -o social-card.png

# ...or headless Chrome, if you don't have rsvg
"/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" \
  --headless --screenshot=social-card.png --window-size=1280,640 \
  --default-background-color=00000000 social-card.svg

# ...or ImageMagick / Inkscape
magick -background none -density 144 social-card.svg -resize 1280x640 social-card.png
inkscape social-card.svg -w 1280 -h 640 -o social-card.png
```
