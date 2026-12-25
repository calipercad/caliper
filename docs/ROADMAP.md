# Caliper — Roadmap

A **spread-out, checkpointed plan** for growing Caliper from a solid v0.1
foundation into a deeply feature-rich, AutoCAD-class terminal CAD toolkit.

## How to use this roadmap

- Each **phase** is an independently shippable milestone with its own version,
  **design**, work items, and a **checkpoint** — a concrete, testable exit
  criterion plus a demo command. A phase is "done" only when its checkpoint
  passes with a green `cargo test`.
- Phases are ordered by dependency and value. You can stop after any phase and
  have a coherent, releasable tool. To **resume across sessions**, find the first
  unchecked box, re-read that phase's Design, and continue — see *Resuming* at
  the bottom.
- Keep [`DESIGN.md`](DESIGN.md) in sync as the data model evolves.

## Status at a glance

**🎉 v1.17 — 28 phases shipped. The eight foundational phases delivered v1.0; phases 9–28 continue beyond it, each its own checkpointed release.**

| Phase | Version | Theme | State |
|---|---|---|---|
| 0 | v0.1 | Foundation | ✅ complete |
| 1 | v0.2 | Robust 2D geometry (booleans, fillets, real holes) | ✅ complete |
| 2 | v0.3 | Text & engraving + layered cut/score/engrave export | ✅ complete |
| 3 | v0.4 | 3D CSG, fillets/chamfers, shell/offset | ✅ complete |
| 4 | v0.5 | Drafting & rendering (HLR, shading, views, arrays, dims) | ✅ complete |
| 5 | v0.6 | Library explosion (15+ maker/craftsman skills) | ✅ complete |
| 6 | v0.7 | AI copilot (inspect-iterate-repair loop) | ✅ complete |
| 7 | v0.8 | Interop & UX (import, undo, watch, richer export) | ✅ complete |
| 8 | v1.0 | Extensibility & release (plugins, fuzz, CI, packaging) | ✅ complete |
| 9 | v1.1 | Parametric expressions & variables | ✅ complete |
| 10 | v1.2 | Robust 2D offset / inset | ✅ complete |
| 11 | v1.2 | Measurement & analysis | ✅ complete |
| 12 | v1.2 | Assemblies & BOM | ✅ complete |
| 13 | v1.3 | 3D edge fillet & chamfer | ✅ complete |
| 14 | v1.4 | Outline / stencil text (TrueType `glyf`) | ✅ complete |
| 15 | v1.5 | 2D constraint sketch solver | ✅ complete |
| 16 | v1.6 | Sketch arcs, circles & curve constraints | ✅ complete |
| 17 | v1.7 | UX: templates, quieter AI, friendly REPL, live TUI | ✅ complete |
| 18 | v1.8 | Caliper: open-core licensing & brand | ✅ complete |
| 19 | v1.9 | Loft | ✅ complete |
| 20 | v1.10 | Non-convex fillets & chamfers | ✅ complete |
| 21 | v1.11 | PDF vector export | ✅ complete |
| 22 | v1.11 | Joinery skills (`shelf_pin`, `drawer`, `tslot_joint`) | ✅ complete |
| 23 | v1.12 | Sweep along a path | ✅ complete |
| 24 | v1.13 | Hollow sweep (profiles with a bore) | ✅ complete |
| 25 | v1.14 | Two new skills (`bevel_gear` + `dovetail_box`) | ✅ complete |
| 26 | v1.15 | 3D sweep paths (helix) | ✅ complete |
| 27 | v1.16 | Robustness & security hardening | ✅ complete |
| 28 | v1.17 | Browser playground (WASM) & kernel P2 | ✅ complete |

---

## Post-1.0 directions

The eight-phase roadmap delivered a coherent v1.0. Growth continues as
independent, checkpointed phases in the same spirit (std-only, text-first,
every fix gets a test). Phases 9–27 are shipped — each detailed below — covering
parametric variables, offset/inset, measurement, assemblies & BOM, 3D edge
fillet/chamfer (convex *and* non-convex), outline/stencil text, the constraint
sketch solver, the UX overhaul, the Caliper rebrand & open-core licensing, loft,
PDF vector export, the joinery + bevel_gear + dovetail_box skills, sweep along a
path (planar, hollow, and helical 3D), and a robustness & security hardening pass
(invalid solids now error; the gear and lathe generators produce watertight
solids; the AI key is kept off the command line). Further candidates:
spline/ellipse sketch geometry, arbitrary user-drawn 3D sweep paths (`path3`
polylines, beyond today's `helix`), variable-radius 3D fillets, a relax-std-only
polish phase (WASM/dylib plugin host, cargo-fuzz, 3MF), and a hosted **Caliper
Cloud** tier.

## Phase 9 — Parametric expressions & variables ✅ (v1.1)

**Objective.** Make designs *parametric*: name a value once and drive the whole
part from it, with arithmetic wherever a number is accepted.

**Delivered.**
- **Variables** — `set <name> <expr>`, `unset`, `vars`. Values are expressions
  over the current variables (`set h $w*2`), stored on the `Interpreter` and
  carried in the undo/redo snapshot.
- **Expressions** — any argument token containing `$` is evaluated: `$name`,
  bare `$w*2`, and `${expr}` braces (escape hatch + string interpolation into
  filenames/text). Only the value side of `key=value` is expanded; tokens with
  no `$` stay literal (fully backward compatible). Skill args inherit variables.
- **Evaluator** (`src/script/expr.rs`) — `+ - * / %`, right-assoc `^`, unary
  sign, parentheses; functions (`sin`/`cos`/`sqrt`/`min`/`max`/`clamp`/`rad`/
  `deg`/…); constants `pi`/`tau`/`e`; clear errors.
- **Round-trip** — `save` records raw lines, so expressions and `set` survive
  verbatim and re-`load` reproduces the scene.

**Checkpoint (met).** `set w 40 ; rect $w $w*2` builds a 40×80 plate; `save`
emits the literal expressions; `undo` reverts a variable; `cargo test` green
(`tests/phase9.rs` + `expr` unit tests), `fmt`/`clippy -D warnings` clean.

---

## Phase 10 — Robust 2D offset / inset ✅ (v1.2)

**Objective.** Grow/shrink a 2D profile by a distance — kerf & tool-radius
compensation, clearances, gaskets, and a correct inward offset.

**Delivered.** `offset <dist>` / `inset <dist>` (`join=round|miter|bevel`,
`seg=`, `miter=`), mutating in place or adding a new entity with `name=`. The
engine (`geom2d::offset`, `Shape::offset`) offsets each contour along its edge
normals, reconnects corners with the chosen join, winding-classifies the result,
and drops any contour an over-large inset erodes away (per-edge reversal test) —
so `inset` past a profile's own width yields an empty result (a clean error).

**Checkpoint (met).** `rect 40 40 ; offset 5` → 50×50 rounded; `inset 6` on a
10 mm square errors; a shape-with-hole offsets outer-out/hole-in; `cargo test`
green (`tests/phase10.rs` + `offset` unit tests).

---

## Phase 11 — Measurement & analysis ✅ (v1.2)

**Objective.** Query designs, not just draw them.

**Delivered.** `measure [target]` (2D area/perimeter/centroid/bbox; 3D
volume/surface-area/centroid/bbox + watertightness & genus); `interfere [a b]`
(pair or all-pairs clash via AABB broad-phase + exact boolean/CSG intersection);
`section <target> [axis=x|y|z] [at=] [name=]` (slice a mesh by an axis plane →
a new 2D outline, `geom3d::section`). New helpers: `Shape::{perimeter,centroid}`,
`Mesh::{surface_area,centroid}`, `Aabb2/Aabb3::intersects`.

**Checkpoint (met).** `measure` of a bored box reports volume, surface, and
genus 1; `section` at mid-height yields the right rectangle; overlapping vs
disjoint `interfere` report correctly; `cargo test` green (`tests/phase11.rs`).

---

## Phase 12 — Assemblies & BOM ✅ (v1.2)

**Objective.** Compose named parts into assemblies, place them, export as one,
and generate a bill of materials.

**Delivered.** `Entity.part` label via `part <label> [target=]`; `assembly
<tag> <members…>` (groups parts so transforms move them as one, reusing the
`group` machinery); `bom [group=]` (quantities by part label, or name with
array digits stripped, with per-part size + total); `export … group=<tag>`
writes a whole assembly. `list` shows `part=`/`group=`; both round-trip `save`.

**Checkpoint (met).** A polar `array` of a bolt → `bom` shows `bolt ×6`; a
labelled part collapses copies; a group translate moves the assembly;
group-aware export writes only the members; `cargo test` green
(`tests/phase12.rs`).

---

## Phase 13 — 3D edge fillet & chamfer ✅ (v1.3)

**Objective.** Round/bevel the edges of a solid `Mesh`, not just the 2D profile
before `extrude` (which leaves the extrusion rims sharp).

**Delivered.** `fillet`/`chamfer` auto-dispatch by kind: a 2D shape rounds its
contour corners (unchanged); a 3D mesh bevels its sharp convex edges
(`geom3d::bevel`). `chamfer` adds one bisector plane per edge; `fillet` adds
`seg` cylinder-tangent planes (a faceted round). The beveled solid is rebuilt by
**vertex enumeration** of the convex polytope bounded by the face planes plus the
cutting planes — exact and closed-manifold by construction, no fragile BSP
chains. `angle=` filters which edges count as sharp (so curved facets aren't
beveled, only true rims/corners).

**Scope.** Convex / prismatic solids (like `shell`); non-convex input is rejected
with a clean error, output is verified a closed manifold.

**Checkpoint (met).** `box 40 40 20 ; chamfer 5` and `; fillet 5 seg=4` stay
closed genus-0 manifolds with volume reduced the right way; the 2D path is
unchanged; a non-convex solid errors; `cargo test` green (`tests/phase13.rs`).

---

## Phase 14 — Outline / stencil text ✅ (v1.4)

**Objective.** Cut-out letters (filled glyphs) from a real font, completing the
one item deferred from Phase 2 — the companion to single-stroke engraving text.

**Delivered.** A std-only, bounds-checked TrueType `glyf` parser
(`geom2d::text::outline`): `head`/`maxp`/`hhea`/`hmtx`/`cmap` (0/4/6/12)/`loca`/
`glyf`, quadratic Bézier flattening with implied on-curve midpoints, composite
glyphs (translation), winding-normalized so holes are correct. `text "…"
font=outline path=<ttf> [seg=]` yields a filled `Shape` that composes with
`offset` (stencil bridges), layers/roles, extrude, and export. Default
`font=stroke` unchanged.

**Scope.** TrueType `glyf` only (`.otf`/CFF rejected cleanly); no kerning; `h` =
em size; a malformed font errors rather than panicking.

**Checkpoint (met).** A synthesized in-memory font (and real system fonts) parse;
outline glyphs are closed contours; an 'O' has one region + one hole; height
scales; unmapped chars advance blank; malformed bytes error; `cargo test` green
(`tests/phase14.rs`).

---

## Phase 15 — 2D constraint sketch solver ✅ (v1.5)

**Objective.** Go from fixed coordinates to a constraint-driven sketcher: say
what's true geometrically and let the solver find the geometry.

**Delivered.** `geom2d::sketch` — a `Sketch` of points + line segments with
constraints `fix`, `coincident`, `horizontal`, `vertical`, `parallel`,
`perpendicular`, `equal`, `distance`, `length`, `angle`, solved by a std-only
Gauss–Newton / Levenberg–Marquardt iteration (numeric Jacobian + an in-tree
dense `solve_linear`), then emitted as a `Shape`. Commands `sketch`, `point`,
`segment`, `constrain`, `solve`, `sketch close`; coordinates/values accept
expressions; undo/redo and deterministic `save` replay cover sketch state.

**Scope.** Points + straight segments; arcs/circles and tangent/radius
constraints are future work. Under-constrained → nearest solution; conflicting →
residual reported, no crash.

**Checkpoint (met).** A constrained 4-point rectangle (`fix` + h/v + two
`length`) solves to the exact size; perpendicular/equal/distance/angle hit their
targets; `undo` restores pre-solve coords; `save` replays bit-identically;
`cargo test` green (`tests/phase15.rs` + `sketch` unit tests).

---

## Phase 16 — Sketch arcs, circles & curve constraints ✅ (v1.6)

**Objective.** Give the constraint sketcher curved geometry: circles, arcs, and
the constraints that relate them.

**Delivered.** Sketch `circle <name> <center> <r>` (radius becomes a solver
variable) and `arc <name> <center> <start> <end>` (endpoints auto co-radial);
constraints `radius`, `tangent` (line–circle & circle–circle), `concentric`,
`point_on`, and `equal` on radii. `sketch close` emits the segment/arc boundary
(arcs tessellated) plus each circle as its own contour (constrained holes).
Inside a sketch `circle`/`arc` route to the sketch; outside they stay the scene
primitives.

**Scope.** Straight segments, circles, circular arcs; splines/ellipses future.

**Checkpoint (met).** A circle with `radius` solves to the right disc; `tangent`
line–circle makes center-to-line distance ≈ r; two circles `tangent` →
center distance ≈ r1+r2; `concentric`+`equal` tie centers/radii; a half-disk
(segment + arc) emits a curved boundary; `cargo test` green (`tests/phase16.rs`
+ `sketch` unit tests).

---

## Phase 17 — UX overhaul ✅ (v1.7)

**Objective.** Make Caliper easier to pick up — without adding a crate.

**Delivered.** A live-preview **TUI** (`cad tui`) with arrow-key orbit + a render
pane that updates as you type, done std-only via `stty` raw mode + ANSI (a guard
restores the terminal on exit/panic; non-TTY falls back to the REPL).
`cad new <name> [template]` scaffolds from `gear`/`box`/`enclosure`/`sketch`/
`washer`/`blank` (+ `--list`). A `tutorial` command/`cad tutorial` tour.
"Did you mean?" suggestions on unknown commands and `cad` subcommands
(`script::command_names`/`suggest`). The AI copilot is quieter — per-step command
summaries and one final render instead of raw prose + repeated renders.

**Scope.** The kernel stays std-only; the CLI stays zero-crate (TUI via `stty`).

**Checkpoint (met).** `cargo test` green incl. suggester, template, TUI-helper
(`decode_key`/`compose_frame`), and quieter-transcript tests; `new box` scaffolds
a runnable file; a typo suggests the fix; `cad tui` opens a live view and
restores the terminal on quit.

---

## Phase 18 — Caliper: open-core licensing & brand ✅ (v1.8)

**Objective.** Turn the toolkit into a project a business can be built around:
one brand, a clear license story, and the legal scaffolding for premium offerings
on top of an open-source core.

**Delivered.** Rebranded all user-facing "cad-assist" strings to **Caliper**
(the `cad` command and `cad-core`/`cad-cli` crate names unchanged). Per-user data
moved to `~/.caliper/` with automatic fallback to a pre-existing `~/.cad-assist/`.
Relicensed MIT → **Apache-2.0** (`LICENSE`, `NOTICE`) for its patent grant and
trademark handling, and added a contributor `CLA.md`, `CONTRIBUTING.md`, and
`LICENSING.md` describing the open-core model (free Apache-2.0 core; separate
commercial editions possible on top). No kernel/geometry changes.

**Scope.** Brand + legal only; `std`-only, zero crates unchanged. Not legal
advice — a lawyer reviews before a commercial launch. The GitHub org move
(`calipercad/caliper`) is a separate, user-gated step.

**Checkpoint (met).** Zero remaining `cad-assist` strings except crate/command
identifiers; `cargo test`/`fmt`/`clippy` green; existing `~/.cad-assist` skills
still load.

---

## Phase 19 — Loft ✅ (v1.9)

**Objective.** Build solids that transition between cross-sections — the last
missing member of the surfacing set (extrude · revolve · sweep · **loft**).

**Delivered.** `loft a b [c ...] [height=H] [seg=N] [name=out]` skins a watertight
solid through 2+ stacked 2D profiles. Each profile is resampled to a common vertex
count by arc length (`geom3d::resample_closed`), forced CCW, and rotation-aligned
to the previous ring to minimize twist; adjacent rings are skinned and the end
profiles capped with the same watertight routine `extrude` uses
(`triangulate_with_holes`), so the output is a verified closed 2-manifold.
`examples/loft-nozzle.cad` demos a round→square transition duct.

**Scope.** `std`-only, zero crates. v1 uses each profile's outer contour — holes
are ignored (documented limitation, like bevel's convex-only).

**Checkpoint (met).** `crates/cad-core/tests/phase19.rs` — equal squares → prism
(volume = area·h), frustum volume within prism bounds, mismatched vertex counts
resample cleanly, 3-section stack, and error paths — plus `cargo test`/`fmt`/
`clippy` green and the example rendering a closed (χ=2) solid.

---

## Phase 20 — Non-convex fillets & chamfers ✅ (v1.10)

**Objective.** Round/bevel the sharp edges of **non-convex** solids — the inside
(concave) corners of L-brackets, notched plates and the like — which the convex
global-polytope method structurally can't handle.

**Delivered.** 3D `fillet`/`chamfer` now route by convexity: convex solids keep
the exact polytope path; **non-convex prismatic (Z-extruded) solids** round their
vertical edges — convex *and* concave — by slicing the constant cross-section
(`geom3d::section`), beveling that 2D profile (`Contour::fillet`/`chamfer`, which
handle inside corners exactly), and re-extruding (`bevel_prismatic`). Exact and
robust. `examples/fillet-bracket.cad` demos a rounded inside corner.

**Scope.** `std`-only, zero crates. Rim (top/bottom) edges stay sharp; a
non-prismatic non-convex solid errors cleanly. The initially-planned per-edge CSG
tool approach was dropped after it proved unreliable where 3+ edges meet at a
corner (chained BSP booleans go non-manifold) — the profile re-extrude is exact
instead.

**Checkpoint (met).** `crates/cad-core/tests/phase20.rs` — fillet & chamfer of an
L-prism and a notched plate stay closed genus-0 manifolds, convex box keeps the
exact path, non-prismatic non-convex errors — plus `cargo test`/`fmt`/`clippy`
green and the example rendering a closed solid.

---

## Phase 21 — PDF vector export ✅ (v1.11)

**Objective.** A press-ready vector output for print/laser shops, alongside the
existing SVG/DXF/G-code/STL/OBJ.

**Delivered.** `export pdf <file>` → a hand-rolled, valid **PDF 1.4**
(`crates/cad-core/src/export/pdf.rs`), **zero new dependencies**: one page,
vector path ops, exact `xref`, `/MediaBox` from the geometry bbox, mm→points,
per-role colors — mirroring the SVG exporter. 2D shapes only; a 3D target errors
(use STL/OBJ). Tests: `crates/cad-core/tests/phase21_pdf.rs`.

## Phase 22 — Joinery skills ✅ (v1.11)

**Objective.** Fill out the laser/woodworking skill library.

**Delivered.** `shelf_pin`, `drawer`, `tslot_joint` (new std-only
`skills/joinery.rs`, registered in `SkillRegistry::with_builtins`) — built-in
skills now 23. Tests: `crates/cad-core/tests/phase22.rs`. Built in parallel with
Phase 21 in an isolated worktree, integrated into one v1.11.0 release.

**Deferred.** `bevel_gear`, `dovetail_box` — larger/riskier; a later round.

---

## Phase 23 — Sweep along a path ✅ (v1.12)

**Objective.** Build solids that follow a path — pipes, tubes, handles, moldings
— the last missing member of the surfacing set (extrude · revolve · loft · sweep).

**Delivered.** `sweep <profile> <path>` (`geom3d::sweep`) carries a 2D
cross-section along a 2D XY polyline path: at each path *station* the profile is
stood up perpendicular to the path (frame N = perp(tangent) in XY, B = +Z,
mitered at interior vertices), stations are skinned with the loft ring pattern,
and the open ends capped via `triangulate_with_holes` — a verified closed
2-manifold. `examples/sweep-pipe.cad` demos a bent round pipe.

**Scope.** `std`-only, zero crates. v1: 2D XY path, single outer profile contour,
open path; faceted (the path polyline is the tessellation). Full 3D paths and
hollow (holed) profiles are future.

**Checkpoint (met).** `crates/cad-core/tests/phase23.rs` — straight path = a
prism (volume = area·length), bent path stays closed genus-0, degenerate
profile/path error — plus `cargo +stable test/fmt/clippy` green and the example
rendering a closed solid.

---

## Phase 24 — Hollow sweep ✅ (v1.13)

**Objective.** Make `sweep` produce real tubes/pipes — a cross-section with a
bore, not just a solid rod.

**Delivered.** `geom3d::sweep` now takes a `&Shape` and honors its holes: at each
path station it lays down the full extrude-style ring (outer + holes) and skins
each loop with `push_wall`, capping the ends with the keyhole-bridged
`triangulate_with_holes` — a verified closed genus-1 solid. No command change: a
profile with a bore (e.g. `skill washer`, or a 2D `subtract`) sweeps hollow
automatically. `examples/hollow-pipe.cad` demos it. A no-hole profile is
unchanged (solid, genus 0).

**Scope.** `std`-only, zero crates. v1: first region (outer + its holes), 2D XY
path, open path, faceted. Multiple disjoint regions deferred.

**Checkpoint (met).** `crates/cad-core/tests/phase24.rs` — hollow straight tube =
annulus prism (exact volume), Euler 0 (genus 1); bent hollow tube Euler 0; solid
profile still genus 0 — plus `cargo +stable test/fmt/clippy` green and the
example measuring genus 1.

---

## Phase 25 — Two new skills ✅ (v1.14)

**Objective.** Round out the skill library with the two deferred generators.

**Delivered.** `bevel_gear` (a straight-cut bevel/conical gear — a toothed
frustum tied to `pitch_angle`, radial trapezoidal teeth + bore; verified closed
manifold) and `dovetail_box` (a flat-pack box with interlocking finger-jointed
corners + base, as 2D laser panels). Built in parallel in isolated worktrees and
integrated into one release — built-in skills now **25**. New modules
`skills/bevel_gear.rs` + `skills/dovetail.rs`; examples `bevel-gear.cad`,
`dovetail-box.cad`.

**Scope.** `std`-only, zero crates. Bevel gear is a simplified straight-cut
(toothed frustum), not a spherical-involute tooth — robustness over fidelity.

**Checkpoint (met).** `all_skills_run_at_defaults` exercises both at defaults;
`bevel_gear_is_closed_manifold` + dovetail in-module tests; `cargo +stable
test/fmt/clippy` green (197 tests).

---

## Phase 26 — 3D sweep paths (helix) ✅ (v1.15)

**Objective.** Let `sweep` follow a path out of the plane — springs, coils,
threads, helical pipes.

**Delivered.** `geom3d::sweep` now takes a 3D path (`&[Vec3]`) carried by a
**rotation-minimizing (parallel-transport) frame** — a twist-free cross-section
along an arbitrary space curve; a planar z=0 path reduces to the old behavior.
New `geom3d::helix(radius, pitch, turns, seg)` + the script surface
`sweep <profile> helix [radius=] [pitch=] [turns=] [seg=]`. Hole-aware (a bored
profile → a hollow coil, genus 1). `examples/spring.cad`.

**Scope.** `std`-only, zero crates. Helix is the exposed 3D path; arbitrary
user-drawn 3D polylines (`path3`) are deferred (a first-class 3D-path entity is a
~118-site `Geometry` refactor).

**Checkpoint (met).** `crates/cad-core/tests/phase26.rs` — solid spring (genus 0),
hollow spring (genus 1), low-pitch square coil stays a closed manifold (frame
doesn't collapse), helix arg validation, scripted helix sweep; `cargo +stable
test/fmt/clippy` green (202 tests); phase23/24 updated to the `&[Vec3]` signature.

---

## Phase 27 — Robustness & security hardening ✅ (v1.16)

**Objective.** Close the gap between "works on clean input" and "safe on real
input": make every bad-input path either produce a correct result or a clear
error — never a silently-wrong or non-manifold "solid" — and get the API key off
the process command line.

**Delivered.**
- **AI bridge.** The Anthropic key goes into a private `0600` curl `--config`
  file (deleted on drop), never argv (`ps`/`/proc` exposure). `jq` is gone —
  the reply is parsed by a small `std`-only JSON reader, and outgoing text is
  JSON-escaped, so a prompt with a quote/newline no longer builds an invalid body.
- **Solid generators.** `extrude`/`loft`/`sweep`/`revolve` run their output
  through a closed-manifold guard: a self-intersecting, degenerate, or open
  profile errors instead of yielding a broken solid.
- **Triangulation.** The ear-clipper's stall fallback now keeps the ears already
  clipped and fans only the remaining near-collinear sliver (it used to fan the
  whole polygon and tear the cap) — this is what let dense involute gear flanks
  triangulate correctly.
- **Gear & lathe.** Fixed an involute-gear ±π angle-wraparound that self-touched a
  tooth across the branch cut, and welded `revolve`'s on-axis points to single
  pole vertices; both now extrude/revolve to watertight closed solids at every
  size.
- **2D offset.** A fold that insets past the feature width is detected and
  dropped (its contract) rather than returned as self-intersecting junk.

**Scope.** `std`-only, zero new deps. Found by auditing and empirically
reproducing each silent-wrong claim; two audited items (off-origin CSG epsilon,
solver non-convergence) did **not** reproduce as real bugs and were deliberately
not "fixed."

**Checkpoint (met).** `crates/cad-core/tests/phase27.rs` (CSG robustness —
off-origin, oblique, sub-mm, inclusion–exclusion) and `phase28.rs` (bad-input
hardening — degenerate/self-intersecting profiles error, valid concave profiles
and all gear sizes stay manifold, offset fold dropped, revolve closes axis
profiles); `cargo +stable test/fmt/clippy` green (237 tests); all 22 examples run.

---

## Phase 28 — Browser playground (WASM) & kernel P2 ✅ (v1.17)

**Objective.** Make Caliper try-able with no install, and clear the remaining
deferred kernel-robustness items.

**Delivered.**
- **Browser playground.** A new `crates/cad-wasm` *edge* crate compiles the
  `std`-only kernel to `wasm32` and exposes a hand-written `extern "C"` ABI
  (`cad_alloc`/`cad_run`/`cad_free`) — **no `wasm-bindgen`, zero third-party
  deps**, keeping the whole stack pure. A static `web/` page (editor + Run +
  preview) runs a `.cad` script and renders SVG (2D) or ASCII (3D), ready for
  GitHub Pages. `cad-core` gained one `#[cfg(unix)]` gate so it builds for wasm;
  native behavior is byte-identical, and CI now builds the wasm target.
- **Revolve tori.** `revolve` wraps an explicitly-closed off-axis cross-section
  into a genus-1 torus; closure is an explicit signal, and open or axis-pinching
  profiles error rather than returning a broken solid. Lathe/cone unchanged.
- **Font-parser DoS bound.** The TrueType `cmap` format-12 reader bounds group
  count and cumulative codepoint span against malicious fonts.
- **Stronger manifold guard.** The solid generators also require an even Euler
  characteristic, independently rejecting odd-genus pinch meshes.
- Kernel cleanup (deduped `rotate_about`/weld/`face_planes`); fixed a broken
  `cad --help` reference example.

**Scope.** `std`-only; the kernel/CLI keep zero third-party crates (the `cad-wasm`
edge crate also has none). PRs #1 (playground) and #2 (kernel P2), each reviewed
before merge.

**Checkpoint (met).** `phase29.rs` (torus closed-manifold incl. CW/open/pinch
boundary cases) + the cmap and `cad-wasm` tests; `cargo +stable test/fmt/clippy`
green (251 tests); all 22 examples run; the playground verified in a browser.

---

## Phase 0 — Foundation ✅ (v0.1)

**Delivered.** Geometry kernel (`Vec/Mat`, `Contour`/`Shape`, `Mesh`,
triangulation, extrude, revolve), the scripting language + `Interpreter` with a
reproducible `history`, five parametric skills (`gear`, `boxjoint`, `honeycomb`,
`washer`, `standoff`), five exporters (SVG/DXF/STL/OBJ/G-code), braille 2D/3D
rendering with feature-edge wireframes, the `curl`/`jq` AI bridge, a REPL and
CLI, five runnable examples, and a test suite (10 tests + doctest, all green).

**Checkpoint (met):** `cargo test` green; all five `examples/*.cad` run and
produce valid files; 3D wireframes are clean; AI fails gracefully without a key.

---

## Phase 1 — Robust 2D geometry (v0.2)

**Objective.** Make 2D genuinely CAD-grade: boolean operations, fillets/chamfers,
and — the headline — **real holes that survive extrusion**.

**Design.**
- **Polygon booleans.** Implement a Greiner–Hormann (or Vatti) clipper over
  `Contour` lists producing a `Shape` (outer + holes). New module
  `geom2d/boolean.rs` exposing `union`, `difference`, `intersection`,
  `xor`. Robustness: snap-rounding to an epsilon grid; handle coincident edges
  and multiple result loops; classify each output loop by winding to assign
  outer-vs-hole. This is the load-bearing algorithm of the phase — budget test
  time accordingly.
- **Holed extrusion.** Once a `Shape` can carry true holes, extend `extrude` to
  triangulate the capped face **with holes** (bridge each hole to the outer
  boundary before ear-clipping, or use a constrained triangulation). This fixes
  the documented v1 limitation so a washer/gear bore is actually hollow in STL.
- **Fillet/chamfer (2D).** Corner rounding/beveling on `Contour` vertices:
  `fillet <r> [target=]`, `chamfer <d> [target=]`. Operates on straight-segment
  joints; arcs are re-tessellated.
- **Exporter fidelity.** Emit true `CIRCLE`/`ARC` in DXF where a contour is known
  to be a circle/arc (tag builders with an optional primitive hint), and real
  `<circle>`/`<rect>` in SVG for cleaner cutter paths.

**Work items.**
- [x] `geom2d/boolean.rs`: `union`/`difference`/`intersection`/`xor` on shapes.
- [x] Winding-based outer/hole classification for boolean results.
- [x] Language: `union`, `subtract`, `intersect` (+ `xor`) commands (2 operands → new entity).
- [x] Rework `extrude` to triangulate holed faces (holes cut through caps).
- [x] `fillet` / `chamfer` commands for 2D contours.
- [x] DXF/SVG: emit primitive `CIRCLE`/`ARC`/`<circle>` when geometry is known.
- [x] Tests: boolean truth table, hole-through-extrude (manifold + Euler/genus
      check), fillet corner count/tangency, exporter primitive emission.

**Checkpoint.** `subtract` a circle from a rect, `extrude`, export STL → the hole
is a real through-hole (verified by a manifold/genus test in code). Demo:
```
rect 40 40 name=plate ; circle 8 name=bore ; subtract plate bore name=part
extrude 5 target=part name=solid ; export stl part.stl name=solid
```
`cargo test` green including a new `hole_is_manifold` test.

**Risks.** Boolean robustness is the classic CAD hard problem. Mitigate with
snap-rounding, a fuzz target (pulled forward from Phase 8 if needed), and a
conservative fallback that reports non-manifold input rather than emitting junk.

---

## Phase 2 — Text & engraving + layered export (v0.3)

**Objective.** First-class text for labels, engraving, and cut files, plus the
**layer semantics Cricut/laser workflows need** (cut vs score vs engrave).

**Design.**
- **Stroke text (engrave/plot).** Embed a public-domain single-stroke Hershey
  font as static data; `text "HELLO" h=10 [font=stroke]` emits open `Contour`s —
  ideal for pen plotters, drag-engravers, and laser scoring. No dependency; the
  font tables are `const` data in `geom2d/text/`.
- **Outline text (cut).** A minimal TrueType (`glyf`) parser producing filled
  `Shape`s for through-cuts, quadratic béziers tessellated to `seg`. Kept
  optional and self-contained (`font=outline path=/…/Font.ttf`).
- **Layers.** Add an optional `layer` (and `role`: cut/score/engrave) to
  `Entity`. SVG export groups by layer with conventional per-role stroke colors
  and `<g inkscape:label>`; DXF writes entities onto named layers. This is what
  makes a single SVG drive a multi-op cutter job.

**Work items.**
- [x] `geom2d/text/` with an embedded single-stroke font + `stroke_text()`.
- [x] `text` command (stroke path); alignment (`align=left|center|right`) & spacing.
- [x] Optional `glyf` outline parser → filled shapes for cutting. *(delivered in
      Phase 14 / v1.4 — `text … font=outline path=<ttf>`.)*
- [x] `Entity.layer` / `role`; `layer <name>` and `role <cut|score|engrave>` cmds.
- [x] SVG layered/colored export; DXF named layers.
- [x] Tests: stroke text bbox/alignment, layered SVG structure, DXF layers.

**Checkpoint.** Engrave a label and export a layered SVG whose cut and engrave
paths are on separate, correctly-colored layers. Demo:
```
text "MAKER" h=12 name=label role=engrave
rect 80 24 rx=4 name=badge role=cut
export svg badge.svg
```
SVG contains two `<g>` layers with distinct stroke colors; `cargo test` green.

**Risks.** TTF parsing scope-creep — keep the outline parser to `glyf` only and
document unsupported tables; stroke text (self-contained) is the primary path.

---

## Phase 3 — 3D CSG, fillets/chamfers, shell (v0.4)

**Objective.** True solid modeling: subtract/union/intersect meshes, round/bevel
edges, and hollow parts.

**Design.**
- **Mesh booleans.** A BSP-based CSG (split each mesh by the other's planes,
  classify fragments inside/outside, recombine) in `geom3d/csg.rs`, exposing
  `union`/`difference`/`intersection` on `Mesh`. Follow the well-trodden
  csg.js/BSP approach; add coplanar-face handling and an epsilon. Validate
  manifoldness on output.
- **Edge fillet/chamfer (3D).** Start with fillets/chamfers on the vertical edges
  produced by `extrude` (analytic — replace the sharp corner with an arc/bevel in
  2D *before* extruding), then generalize to mesh-edge rounding later.
- **Shell / offset.** `shell <thickness>` to hollow a solid (offset inward and
  subtract) — critical for enclosures and print weight.

**Work items.**
- [x] `geom3d/csg.rs`: BSP build, clip, invert, `union`/`difference`/`intersection`
      (plus a T-junction healing pass so output is a strict closed 2-manifold).
- [x] Language: `union`/`subtract`/`intersect` auto-dispatch by geometry kind.
- [x] `shell <t>` on meshes (convex/prismatic-limited). 3D edge rounding is the
      profile workflow: `fillet`/`chamfer` the 2D profile, then `extrude`.
- [x] Manifold / signed-volume validators used by tests (from Phase 1).
- [x] Tests: box−cylinder genus/volume, union & intersection volume, disjoint
      union, shell wall, command auto-dispatch, rounded-extrude.

**Checkpoint.** `box − cylinder` yields a solid with a real bored hole, exported
STL passes the manifold validator. Demo:
```
box 40 40 20 name=block ; cylinder 8 30 name=drill ; translate 20 20 -5 target=drill
subtract block drill name=holed ; export stl holed.stl name=holed
```
`cargo test` green with a `csg_manifold` test.

**Risks.** CSG numerical robustness. Mitigate with plane snapping, a fuzz target,
and clear "input not manifold / self-intersecting" errors instead of silent bad
output. Ties back to Phase 8 fuzzing.

---

## Phase 4 — Drafting & rendering (v0.5)

**Objective.** Make the terminal preview read like an engineering tool, and add
the transforms/layout every real drawing needs.

**Design.**
- **Rendering upgrades.** Hidden-line removal for 3D (depth-sort faces, or a
  z-buffer over the braille grid); optional shaded mode using ANSI grayscale via
  half-block characters and a light direction; on-screen axes/grid and a scale
  bar. New `render` modes: `shade`, `hlr`.
- **Multi-view & iso.** `view top|front|right|iso` presets; `render layout=views`
  to tile four viewports (three orthographic + iso), the classic CAD sheet.
- **Dimensioned drawings.** A dimensioning pass that annotates a 2D shape's bbox
  and key features with witness/extension lines and measured text (reusing Phase
  2 stroke text). `dim <target>` and export to SVG/DXF as a drawing sheet.
- **Layout ops.** `array linear|polar|grid`, `mirror axis=x|y|z`, `group`/`ungroup`
  — so a single tooth/bolt becomes a ring/grid, and assemblies move as one.

**Work items.**
- [x] HLR and `shade` (ANSI half-block) renderers; scale-bar overlay.
- [x] `view` presets (iso/top/front/right) + `render layout=views` tiling.
- [x] `array` (linear/polar/grid), `mirror`, `group`/`ungroup` (group tag on `Entity`).
- [x] Dimensioning pass (`dim`) + drawing-sheet SVG (reuses role layers).
- [x] Tests: array counts/positions, mirror symmetry, HLR edge culling, shade,
      view tiling, group transform, dim sheet.

**Checkpoint.** A polar `array` of a single gear tooth reconstructs a full gear;
`render layout=views` shows four correct viewports; a dimensioned rect exports a
readable SVG sheet. `cargo test` green.

**Risks.** HLR performance on dense meshes — cap resolution and cull by silhouette
first. Dimensioning aesthetics are iterative; ship "correct and legible" first.

---

## Phase 5 — Library explosion (v0.6)

**Objective.** Deliver "extremely feature rich" as a *breadth* of parametric
skills for makers, woodworkers, and machinists — the payoff of Phases 1–4.

**Design.** Each skill is a `Skill` impl (or, where purely 2D/compositional, a
shipped script-skill) leaning on the now-available booleans, fillets, text, and
arrays. Group by audience. Where a skill needs holes/subtraction it depends on
Phase 1/3 (call it out in the skill's doc).

**Candidate skills (target ≥15).**
- *Makers/electronics:* `gridfinity` bins/baseplates, `enclosure` (2-part snap/
  screw box with standoffs & vents), `standoff_grid`, `cable_clip`, `knob`.
- *Mechanical:* `sprocket` (roller-chain), `pulley` (GT2/HTD), `bevel_gear`,
  `rack`, `cam`, `bearing_spacer`, `flange`.
- *Woodworking/CNC:* `dovetail_box`, `living_hinge`, `tslot_joint`, `drawer`,
  `shelf_pin`, `template` (router template with guide bushing offset).
- *Craft/Cricut:* `card` (fold lines as score layer), `box_template` (gift box
  net), `stencil`, `monogram` (text + frame), `mandala` (polar-arrayed motif).

**Work items.**
- [x] Implemented 15 new skills across 3 modules (`mechanical`/`maker`/`craft`):
      flange, sprocket, rack, pulley, cam; gridfinity, enclosure, standoff_grid,
      knob, cable_clip; monogram, mandala, card, box_template, living_hinge.
- [x] `docs/SKILLS.md` gallery (grouped tables + braille previews).
- [x] `all_skills_run_at_defaults` smoke test iterating `SkillRegistry` (≥20
      built-ins), gridfinity-manifold checkpoint, + targeted shape checks.

**Checkpoint.** `skills` lists ≥15 built-ins besides the original five; every
skill runs at defaults in a single smoke test; the gallery doc builds. Demo:
```
skill gridfinity units_x=3 units_y=2 name=bin ; render mode=3d
```
`cargo test` green with a `all_skills_run_at_defaults` test.

**Risks.** Scope. Timebox each skill; a script-skill is acceptable where it
suffices. Prefer correct, well-parameterized skills over many shallow ones.

---

## Phase 6 — AI copilot (v0.7)

**Objective.** Turn the single-shot `ai` into an **iterative copilot** that can
inspect what it built, correct errors, and refine toward a described goal.

**Design.**
- **Tool-use loop.** Give the model a small tool set mapped to the interpreter:
  `run_commands`, `render` (returns the braille preview as text), `list`/`bbox`
  (returns scene state), and `errors`. Loop: generate → execute → feed back
  render+state/errors → refine, until the model declares done or a step budget is
  hit. Implemented in `ai/agent.rs`; still only `curl`/`jq`, now multi-turn with
  a JSON message array.
- **Repair on error.** When a generated command fails, return the exact error to
  the model for a fix rather than aborting (`ai` currently aborts on first error).
- **Skill-aware retrieval.** Include the skill list + usages (and user
  script-skills) in context so the model prefers parametric skills over ad-hoc
  geometry.
- **UX.** `ai edit "<change>"` refines the current scene; `ai fix` repairs the
  last failed run; optional streaming of the model's commands as they arrive.

**Work items.**
- [x] `ai/agent.rs`: multi-turn message array, conversational command protocol,
      step budget, per-turn atomic rollback.
- [x] `Transport` trait + `CurlTransport` + offline `MockTransport` (the seam);
      loop drives the interpreter (`exec_line`/render/list) and feeds errors back.
- [x] `ai` iterates by default + `ai edit "<change>"` + `ai fix` (one-shot is
      early convergence on `DONE`).
- [x] Skill usages (name+summary+usage) injected into the system prompt.
- [x] Tests: `tests/phase6.rs` loop harness via `MockTransport` (no network) —
      repair convergence, step-budget termination, one-shot, atomic rollback.

**Checkpoint.** With a mocked transport, the copilot converges a task that
requires one self-correction (a first attempt errors, second succeeds) and
terminates within budget. With a real key, `ai "…"` visibly iterates. `cargo
test` green (mocked, offline).

**Risks.** Non-determinism and cost. Bound steps and tokens; make the loop fully
testable offline via a transport trait so CI never hits the network.

---

## Phase 7 — Interop & UX (v0.8)

**Objective.** Round-trip with the outside world and make daily use pleasant.

**Design.**
- **Import.** SVG path/`<rect>`/`<circle>` → `Shape`; DXF `LWPOLYLINE`/`CIRCLE`/
  `ARC` → `Shape`; ASCII+binary STL → `Mesh`. New `import <file>` command and
  `geom2d`/`geom3d` readers. Enables "edit this existing cut file."
- **Editing UX.** `undo`/`redo` (snapshot or command-inverse stack), REPL
  tab-completion for commands/skills/entity names, `watch <file.cad>` to
  re-render on save, a `~/.caliper/config` for defaults (units, seg, render
  size), and error messages that suggest the nearest command/skill.
- **Richer export.** Binary STL, 3MF, PDF (vector) for print shops, and G2/G3
  arc output in G-code for smoother CNC/plot paths.

**Work items.**
- [x] SVG/DXF/STL (ASCII+binary) importers + `import` command (new `import/`).
- [x] `undo`/`redo`: `(scene, history)` snapshot stack.
- [x] `watch` mode (CLI, mtime poll) + `~/.caliper/config.cad` at startup.
- [x] Binary STL export + G2/G3 arcs in G-code.
- [~] REPL tab-completion, 3MF, PDF — **deferred** (real completion needs
      raw-terminal/line-editor crates and 3MF a ZIP container, both at odds with
      the std-only, zero-dependency principle; revisit if that rule is relaxed).
- [x] Tests: import→export round-trips (svg/dxf/stl), undo restores, gcode arcs.

**Checkpoint.** Import an SVG produced earlier, modify it, and re-export with no
geometry loss; `undo` returns the scene to its previous state exactly. Demo:
```
import badge.svg ; scale 1.5 ; export svg badge-big.svg
```
`cargo test` green with a `svg_roundtrip` and `undo_restores` test.

**Risks.** Import format sprawl. Support the common subset well; reject the rest
with clear messages rather than silently mangling.

---

## Phase 8 — Extensibility & release (v1.0)

**Objective.** Make the library truly extensible by third parties and ship a
polished, trustworthy 1.0.

**Design.**
- **Plugins.** A stable way to add native skills without forking: either a
  WASM skill host (sandboxed, portable) or a documented dynamic-library ABI, with
  `cad plugin add/list/remove` and a discovery dir. Prefer WASM for safety if the
  `std`-only rule can be preserved at the host boundary.
- **Correctness infra.** Property tests (triangulation always produces n-2
  triangles with correct total area; booleans preserve area invariants) and
  `cargo-fuzz` targets for the triangulator and CSG. Benchmarks for the hot paths.
- **Release.** CI (build/test/clippy/fmt on push), prebuilt binaries, `cargo
  install` support, a Homebrew formula, and a docs site generated from
  `reference.txt` + these docs.

**Work items.**
- [x] Plugin model = std-only **script-skills** + `cad plugin list|new|add|remove`
      + `docs/PLUGINS.md` (native `Skill` trait also documented).
- [x] Randomized std-only property tests (seeded PRNG) for triangulate / boolean
      / CSG invariants (`tests/properties.rs`); `Mesh::signed_volume` added.
- [x] CI workflow gating fmt + `clippy -D warnings` + build + test; all clippy
      warnings cleaned.
- [x] Packaging: Cargo metadata, `cargo install` support, README polish, a
      Homebrew formula template (`dist/`).
- [~] WASM/dylib plugin host, `cargo-fuzz`, prebuilt binaries + a generated docs
      site — **post-1.0** (external deps / nightly, at odds with the std-only,
      zero-dependency kernel; script-skills + seeded property tests cover the
      need today).

**Checkpoint.** A third-party plugin loads and its skill appears in `skills`;
fuzz targets run clean for a fixed corpus; CI is green; `cargo install` yields a
working `cad`. Tag **v1.0**.

**Risks.** Plugin ABI stability is a long-term commitment — version it explicitly
and keep the surface minimal.

---

## Resuming across sessions

1. Open the **Status at a glance** table; the first non-✅ row is the active phase.
2. Re-read that phase's **Design** and **Work items**; the first unchecked box is
   the next task.
3. Make the change, add its test, and only check the box when `cargo test` is
   green. When every box in a phase is checked **and** its Checkpoint demo passes,
   flip the phase to ✅, bump the version, and add a `CHANGELOG` entry.
4. If the data model changed, update [`DESIGN.md`](DESIGN.md) in the same commit.

Each checkpoint is a safe stopping point: the tool is coherent and releasable
there, so work can pause and resume without losing the thread.
