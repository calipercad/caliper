# Show HN: Caliper — terminal-native parametric CAD in pure Rust (zero deps, AI copilot)

> **Launch post draft.** Platform-ready copy for Show HN / r/3Dprinting /
> r/rust / a blog. Honest and concrete — no hype. Pick a headline, trim the
> sections you don't need, and paste.

---

## One-line pitch

**Caliper is a terminal-native, AI-assisted parametric CAD toolkit in pure Rust —
your design is a `.cad` script you can diff, version, and pipe, and the whole
geometry kernel is `std`-only with zero third-party crates.**

## Headline variants

Pick one for the channel:

- **Show HN:** *Show HN: Caliper — terminal-native parametric CAD in pure Rust (zero dependencies)*
- **Alt (AI angle):** *Show HN: A scriptable CAD toolkit where "design" is a text file and the AI types the same commands you do*
- **r/rust:** *Caliper: a std-only CAD kernel — exact-integer 2D booleans, BSP 3D CSG, and a constraint solver, no crates*
- **r/3Dprinting / r/functionalprint:** *I built a terminal CAD tool that exports print-ready STL from a tiny text language (and can design parts from a sentence)*
- **Blog / portfolio:** *Caliper: what it takes to write a dependency-free CAD kernel*

---

## The post

### What it is

Caliper is a parametric CAD toolkit that lives entirely in your terminal. You
describe a part in a small line-based language — one command per line — preview
it as braille line-art right in the terminal, and export real, machine-ready
files: **STL/OBJ** for 3D printing, **SVG/DXF/PDF** for laser cutters and vinyl
machines, and **G-code** (with real G2/G3 arcs) for plotters and CNC.

Because a design is just a `.cad` text file, it's **scriptable, diffable, and
reproducible**. You version-control it, review it in a PR, generate it in CI,
and regenerate a whole family of parts by changing one number. No GUI to
click through, no project binary to reverse-engineer in `git diff`.

```
$ cad
┌─────────────────────────────────────────────────────────────┐
│  Caliper — terminal CAD with AI + parametric skills        │
└─────────────────────────────────────────────────────────────┘
  try:  box 40 40 20          a solid, then `render`
        skill gear teeth=24   a parametric gear
        ai a phone stand      design it with Claude
  tutorial · help · skills · quit
cad>
```

Two things make it unusual:

1. **The whole kernel is `std`-only Rust — zero third-party crates.** Triangulation,
   4×4 matrices, the exact-integer boolean clipper, braille rasterisation, a
   TrueType font reader, even JSON string-escaping — all implemented in-tree, a
   few dozen lines each. It compiles offline, pulls nothing at build time, and
   stays auditable and air-gappable. The only external things it ever touches
   are `curl` (for the AI bridge's TLS) and `stty` (for the live TUI's raw mode),
   at the very edges.

2. **An AI copilot that speaks the same language you do.** `ai "a 24-tooth gear
   with a 5mm bore, 6mm thick"` runs an inspect→run→repair loop: the model emits
   ordinary `.cad` commands, Caliper runs them and feeds back the render + entity
   list (and any error), and it iterates until the part matches. There is no
   separate "AI format" — anything the AI makes, you can type, and vice-versa.
   That keeps the whole surface honest and testable.

### Who it's for

Makers and engineers who already think in code: 3D printing, laser/CNC,
pen-plotting and vinyl, and **automation** — generating parts in CI, driving a
part library from a spreadsheet of parameters, keeping a BOM in git. If you
like OpenSCAD's "CAD is code" model but want a constraint sketcher, a real
measurement/analysis layer, an AI copilot, and a single dependency-free binary,
that's the niche.

### Why terminal-native + zero-dependency (the honest version)

This isn't terminal-for-aesthetics. Two concrete payoffs:

- **Text is the interface, so everything downstream is free.** Scriptable means
  CI-able. Diffable means reviewable. Reproducible means a design from a year
  ago still builds the same bytes today. A parametric model becomes *a model,
  not a drawing* — change `set size 60` to `80` and the bolt circle, bore, and
  hole array all re-derive.

- **Zero dependencies is a security and longevity story.** A CAD kernel with no
  crate supply chain is one you can audit end to end, build with no network, and
  run on an air-gapped machine. It also ages well: nothing to break when an
  upstream crate yanks a version. The discipline is a feature, not a flex — it
  forced small, well-tested, legible implementations instead of pulling a
  10k-line geometry crate nobody on the team understands.

### A concrete worked demo

Real commands, real output (nothing faked). A solid block with a drilled
through-hole — 3D CSG, mass properties, and a cross-section:

```
cad> units mm
cad> box 60 40 20 name=blk
cad> cylinder 8 30 name=bore
cad> translate 30 20 -5 target=bore     # center the drill, poke through
cad> subtract blk bore name=block       # a real through-hole (mesh CSG)
cad> measure block
'block' (3D)
  volume    43990.235 mm³
  surface   9403.616 mm²
  centroid  (30.000, 20.000, 10.000)
  bbox      60.000×40.000×20.000 mm
  closed    yes (χ=0, genus 1)
cad> section block axis=z at=10 name=slice   # slice it → a 2D outline + hole
cad> export stl block.stl name=block
```

Note `closed yes (χ=0, genus 1)` — Caliper verifies the output is a watertight,
closed 2-manifold and reports its genus (1 = one through-hole), so you catch a
broken solid *before* it reaches your slicer.

A parametric part — one set of numbers drives the whole thing:

```
cad> set size 60       # outer diameter
cad> set bolts 6       # number of bolt holes
cad> circle $size/2 name=body
cad> circle $size/5 name=center
cad> subtract body center name=flange
cad> circle $size/20 name=bolt
cad> translate $size*0.36 0 target=bolt
cad> array $bolts kind=polar about=origin target=bolt name=bolts
cad> export svg flange.svg
cad> export dxf flange.dxf
```

A constraint sketch — give rough guesses and geometric relations, let the solver
find the exact geometry, then extrude it:

```
cad> sketch gusset
cad> point a 0 0
cad> point b 45 3                # deliberately rough guesses
cad> point c 2 28
cad> segment base a b
cad> segment vert a c
cad> segment hyp  b c
cad> constrain fix a
cad> constrain horizontal base
cad> constrain vertical vert
cad> constrain length base 50
cad> constrain length vert 30
cad> solve
solved: 3 iters, residual 1.32e-8, 4 free coords, 4 equations
cad> sketch close name=gusset    # → an exact 50×30 right triangle
cad> extrude 6 target=gusset name=part
cad> measure part
'part' (3D)
  volume    4500.000 mm³
  closed    yes (χ=2, genus 0)
```

Or design from a sentence (needs an Anthropic API key):

```sh
export ANTHROPIC_API_KEY=sk-ant-...
cad ai "a hexagonal coaster 90mm across with a 10mm rim engraving groove"
```

The runnable scripts for all of the above live in [`examples/`](../../examples)
— `cad run examples/bored-block.cad`, `examples/sketch-to-part.cad`,
`examples/parametric-flange.cad`, `examples/print-gear.cad`,
`examples/spring.cad` (a compression spring swept along a helix), and more.

### What's in the box

- **Exact 2D geometry:** integer-exact booleans (union/difference/intersection/xor),
  fillet/chamfer, polygon offset/inset — real holes that survive extrusion.
- **3D solids & CSG:** extrude (with holes), revolve, loft, sweep (including
  along a 3D helix), BSP mesh booleans, shell, 3D edge fillet/chamfer — all
  manifold-verified.
- **A 2D constraint solver:** points, segments, arcs, circles; constraints like
  perpendicular, tangent, equal, distance, radius, concentric; `solve` finds the
  geometry (Levenberg–Marquardt).
- **25 parametric "skills":** gears, sprockets, pulleys, cams, bevel gears,
  gridfinity bins, enclosures, living hinges, box joints, dovetail boxes,
  monograms… driven by real engineering math. Add your own as `.cad`
  script-skills, no recompile.
- **Measurement & analysis:** area, volume, centroid, surface area, genus,
  interference/clash checks, planar cross-sections, and a BOM for assemblies.
- **Text as geometry:** single-stroke engraving font (built in) and filled
  TrueType outlines for through-cuts and stencils.
- **I/O:** import SVG/DXF/STL; export SVG, PDF, DXF, G-code, STL (ASCII+binary),
  OBJ — all in real-world units, layered by role (cut/score/engrave).
- **Approachable:** `cad new <name> <template>`, a `tutorial`, a live-preview
  `cad tui` (orbit with the arrow keys and watch it re-render as you type), and
  "did you mean?" suggestions on typos.

### What it's **not** (read this before you file an issue)

Being honest about the boundary is the whole point:

- **It's mesh-based, not B-rep.** 3D geometry is triangle meshes, not a boundary
  representation with analytic surfaces. So there are **no exact fillets, no
  NURBS, no analytic surface continuity**. It's the right model for 3D printing,
  laser, and CNC — not for surfacing a car body.
- **3D edge rounding and shell are convex/prismatic.** Filleting/chamfering and
  shelling work on convex and prismatic (Z-extruded, incl. concave corners)
  solids; rounding an arbitrary concave mesh's edges is future work.
- **It's tuned for clean input.** The exact-integer boolean core is robust, but
  the toolkit assumes well-formed profiles and solids; it will *tell you* when a
  solid comes out non-manifold rather than hand you junk, but it is not a mesh
  repair tool for arbitrary scanned garbage.
- **It is not a SolidWorks / Fusion 360 replacement.** No GUI, no assembly
  mates/history timeline of that depth, no drawing-standards engine, no
  simulation. The closest comparison is **OpenSCAD** — maker-focused code-CAD —
  and Caliper trades OpenSCAD's GUI preview and large ecosystem for a constraint
  sketcher, a measurement layer, an AI copilot, pure-Rust embeddability, and the
  zero-dependency guarantee.

The honest summary: **an impressively disciplined, dependency-free, scriptable
CAD toolkit with an AI copilot** — not a CAD revolution. If that's your kind of
tool, I'd love your feedback.

### Try it

```sh
# Homebrew (macOS/Linux)
brew tap calipercad/caliper && brew install caliper

# ...or Cargo, straight from the repo — no crates.io trust needed
cargo install --git https://github.com/calipercad/caliper cad-cli

cad                       # interactive shell
cad tutorial              # 60-second guided tour
cad run examples/bored-block.cad
```

Pure Rust, `std`-only kernel, zero cargo dependencies, Apache-2.0, 237 tests,
CI green. Repo: **github.com/calipercad/caliper**

Happy to go deep on any of the geometry internals in the comments — the
exact-integer boolean arrangement, the BSP CSG, the parallel-transport sweep
frames, or the gear bug that our own manifold-guard caught. There's a companion
engineering write-up at [`docs/launch/engineering.md`](engineering.md).
