# The hard problems we solved building Caliper

> A technical write-up for a senior reviewer. Caliper is a terminal-native
> parametric CAD toolkit in pure Rust whose geometry kernel (`cad-core`) is
> `std`-only — **zero third-party crates**. That constraint is the throughline
> of everything below: every hard problem had to be solved in-tree, in a few
> dozen to a few hundred legible lines, because reaching for a crate wasn't an
> option.

CAD geometry is a field where the hard part isn't the happy path — it's that
the happy path and the pathological case differ by one floating-point ulp.
Below are five problems where that showed up, what the robust answer was, and
where the code lives.

---

## 1. Exact-integer 2D booleans via a snap-rounded arrangement

**The problem.** Polygon boolean ops (union / difference / intersection / xor)
are the canonical "looks easy, is a minefield" algorithm. Two edges that cross
*almost* at a shared vertex, three edges that are *almost* collinear, a vertex
that lands *almost* on an edge — every one of those is a branch in the code, and
floating-point makes the branch condition unreliable. Classic sweep-line
clippers built on `f64` orientation tests are where CAD kernels go to acquire
their reputation for fragility.

**The approach.** Caliper's clipper (`crates/cad-core/src/geom2d/boolean.rs`) is
a **snap-rounded planar-overlay arrangement** that makes every *topological*
decision in exact integer arithmetic:

1. Both operands' edges are snapped onto a shared integer lattice. The grid is
   chosen as `ext · 1e-9` so coordinates stay bounded to roughly `2^30`.
2. Edges are split into **atomic** (crossing-free) sub-edges using exact `i128`
   intersection tests.
3. Each atomic edge is classified as a result-boundary edge by probing its
   midpoint's membership against the **original float loops** (a ray-cast
   winding number).
4. Surviving edges are traced into loops by **exact rotational ordering**
   (interior-on-left), then classified outer/hole by nesting depth.

The key design decision is the split of labor: **topology is exact, membership
is float.** Orientation, crossing, collinearity, and angular order — every
decision that, if inconsistent, produces a self-intersecting or non-manifold
result — is computed in `i128` on the lattice and is therefore *exactly*
consistent. Only the in/out question consults the float loops, via a winding
number that is immune to the snap.

The bound is the whole trick. With lattice coords `≲ 2^30`:

```rust
// crates/cad-core/src/geom2d/boolean.rs
/// Exact orientation of `c` relative to the directed line `a -> b`.
/// `> 0` left (CCW), `< 0` right (CW), `0` collinear. Computed in `i128`.
fn orient(a: IPt, b: IPt, c: IPt) -> i128 {
    let abx = (b.x - a.x) as i128;
    let aby = (b.y - a.y) as i128;
    let acx = (c.x - a.x) as i128;
    let acy = (c.y - a.y) as i128;
    abx * acy - aby * acx   // products ~2^61, intersection numerators ~2^93 — all fit i128
}
```

`orient` products land around `2^61` and intersection numerators around `2^93`,
both comfortably inside `i128`. No bignum library, no `num` crate — the
arithmetic is chosen to fit a native integer type exactly.

**Why it's robust.** Because the combinatorial core never consults a float, the
classic degeneracies (near-coincident vertices, near-collinear edges) can't flip
a decision inconsistently. And when the input genuinely *is* broken, a
balance/trace guard returns a clean `"non-manifold or self-intersecting"` error
instead of silently emitting garbage — which turns out to matter a lot (see §3).

---

## 2. BSP-tree 3D CSG with T-junction healing

**The problem.** 3D constructive solid geometry (`subtract`/`union`/`intersect`
on meshes) has the same degeneracy story as 2D, plus the extra burden that the
*output* must be a strict closed 2-manifold or every downstream consumer — the
volume integral, the STL exporter, the next boolean — inherits the damage.

**The approach.** `crates/cad-core/src/geom3d/csg.rs` is a BSP-tree kernel in the
csg.js lineage: each solid becomes a BSP tree of its polygons, the trees
clip each other's polygons, and the surviving polygons are reassembled per the
op. The important addition on top of the textbook algorithm is a **T-junction
healing pass**: after clipping, an edge of one triangle can terminate against a
stray vertex sitting in the *middle* of a neighbouring edge — geometrically
fine, topologically a hole. The pass subdivides those edges at the stray
vertices so the result is a strict closed 2-manifold, not a visually-correct
mesh with invisible cracks.

Non-manifold input is rejected up front with a clean error rather than
processed into nonsense. The `union`/`subtract`/`intersect` commands
auto-dispatch: meshes go here, 2D shapes go to the exact-integer clipper from §1.

**Verification is first-class.** `Mesh::is_closed_manifold` does a half-edge
balance check and `euler_characteristic` computes V−E+F → genus, so every solid
can be asked *"are you watertight, and what's your topology?"* This is what lets
`measure` print `closed yes (χ=0, genus 1)` for a block with one through-hole —
and it's the guard that caught the bug in §3.

---

## 3. The gear bug we found with our own manifold guard

This is the story I'd tell first, because it's the one where the infrastructure
paid for itself.

**The symptom.** The involute-gear skill
(`crates/cad-core/src/skills/gear.rs`) builds a true involute tooth profile and
extrudes it into a solid. For most tooth counts it was fine. For certain sizes
the extruded solid came out **non-manifold** — and we knew, immediately and
precisely, because the §2 manifold guard refused it instead of writing a subtly
broken STL.

**The root cause: a branch-cut self-touch.** Each tooth's tip and root are
circular arcs between two computed angles. Angles came from `Vec2::angle()`,
which returns a value in `(-π, π]`. A tooth positioned so that its arc straddles
that **±π branch cut** had its two endpoint angles land on opposite sides of the
discontinuity — so naive interpolation swept the arc *the long way around the
gear*, placing the tip/root points on the far side of the part. The profile
touched itself; the extrusion was non-manifold.

**The fix.** Interpolate along the *short* arc by normalising the angular delta
into `(-π, π]` before stepping:

```rust
// crates/cad-core/src/skills/gear.rs
// `Vec2::angle` returns a value in (-π, π], so a tooth straddling that branch
// cut (e.g. the one at ±π) would otherwise interpolate the long way round and
// place its tip/root points on the opposite side of the gear — a self-touch
// that makes the profile non-simple and the extruded solid non-manifold.
let lerp_angle = |a0: f64, a1: f64, frac: f64| -> f64 {
    let mut da = a1 - a0;
    while da > PI  { da -= TAU; }
    while da < -PI { da += TAU; }
    a0 + da * frac
};
```

**Why this is the interesting part.** The headline isn't "we had a bug." It's
that a geometry kernel's bugs are *silent by default* — a non-manifold solid
looks fine on screen and only explodes three steps later inside someone's
slicer. The design principle "**every 3D op verifies its output is a closed
manifold**" turned an invisible, data-dependent corruption into a loud,
reproducible, fix-with-a-test failure at the exact moment it was introduced. We
found our own headline bug because we built the thing that could see it.

The same hardening pass fixed a sibling issue in the same gear profile: a dense
concave involute flank could stall the ear-clipping triangulator down to a
near-collinear sliver, and the fallback fanned the *whole* polygon and tore the
cap. It now keeps the successfully-clipped ears and fans only the residual
sliver, so the cap stays watertight. Both are locked by tests in
`crates/cad-core/tests/phase28.rs`.

---

## 4. Rotation-minimizing (parallel-transport) sweep frames

**The problem.** `sweep` carries a 2D cross-section along a 3D path (a bent pipe,
or a `helix` for springs/coils/threads). At each path station you need a local
frame — "which way is the profile's local X and Y right now?" The obvious choice
is a Frenet frame (tangent, normal, binormal from the curve's derivatives), but
the Frenet normal **flips** at inflection points and **spins wildly** where
curvature is low, so the swept surface twists or pinches. You want a frame that
rotates only as much as the path forces it to — a *rotation-minimizing frame*.

**The approach.** `crates/cad-core/src/geom3d.rs::sweep` builds the frame by
**parallel transport** (discrete double-reflection's cheaper cousin):

1. Compute a unit tangent `T` at each station — averaged at interior vertices,
   single-segment at the open ends.
2. Seed a normal `N₀ ⊥ T₀` once (picking a seed axis least aligned with `T₀`
   for numerical safety).
3. Carry `N` forward station to station by the **minimal rotation that takes
   `Tᵢ₋₁` to `Tᵢ`** — rotate `N` about `Tᵢ₋₁ × Tᵢ` by the angle between the
   tangents. The bitangent is `B = Tᵢ × N`, right-handed.

```rust
// crates/cad-core/src/geom3d.rs
// Rotation-minimizing (parallel-transport) frame. Seed N0 ⊥ T0, then carry N
// forward by the minimal rotation T_{i-1}→T_i; the bitangent is T_i × N each
// station. A planar z=0 path keeps N in XY and B ≈ ±Z — i.e. the original 2D behavior.
let mut n = t0.cross(seed).normalized();
for i in 0..stations {
    if i > 0 {
        let axis = tangents[i - 1].cross(tangents[i]);
        if axis.len() > EPS {
            let angle = tangents[i - 1].dot(tangents[i]).clamp(-1.0, 1.0).acos();
            n = rotate_about(n, axis.normalized(), angle);
        }
    }
    let b = tangents[i].cross(n).normalized();
    // place the ring at path[i] using (n, b) as the in-plane basis
}
```

**The property that makes it correct-by-construction:** a planar `z = 0` path
keeps `N` in the XY plane and `B ≈ ±Z`, which is *exactly* the original 2D sweep
behaviour. So the 3D generalisation is a strict superset — planar paths are
byte-for-byte unchanged, and the helix "just works" with no twist. The swept
tube reuses the loft ring-skin and the keyhole-bridged caps, so a profile with a
bore sweeps into a genuine hollow pipe (genus 1), verified closed. The helix
spring in `examples/spring.cad` measures `closed yes` with a real wire volume.

---

## 5. The 2D constraint solver (Levenberg–Marquardt)

**The problem.** A constraint sketcher lets you say "these two sides are equal,
this corner is a right angle, that edge is 40 mm long" and *solves* for the
geometry. That's a nonlinear least-squares problem: each constraint is a
residual equation, the free variables are the non-fixed point coordinates (and
circle radii), and you want the configuration that drives all residuals to zero.
And `math.rs` has no general linear algebra — no `nalgebra`, no `ndarray`.

**The approach.** `crates/cad-core/src/geom2d/sketch.rs` is a **Gauss–Newton
iteration with Levenberg–Marquardt damping**, all in-tree:

- **Free variables** are enumerated through a `Var` enum (point X, point Y,
  circle radius), so coordinates and radii solve in one system.
- **Residuals** — one or two entries per constraint (`fix`, `coincident`,
  `horizontal`/`vertical`, `parallel`/`perpendicular`, `equal`, `distance`,
  `length`, `angle`, `radius`, `tangent`, `concentric`, `point_on`).
- The **Jacobian** is numeric (central finite differences, step `scale · 1e-6`)
  — no symbolic differentiation to maintain per constraint type.
- The LM step solves the damped normal equations with a small in-tree **dense
  linear solve**, adapting `λ` (seeded at `1e-3`) up on a worse step and down on
  a better one — the standard trust-region-ish behaviour that makes it converge
  where raw Gauss–Newton diverges.

**Determinism was a hard requirement, and it shaped the code.** Residual and
Jacobian assembly **walk ordered `Vec`s only — never a `HashMap`** — so a solve
is bit-identical every run. That's not a nicety: `save` records the `solve` line
and replay re-runs it, so if the solver weren't deterministic, a saved `.cad`
file wouldn't round-trip to the same geometry. The whole parametric story
(`set`/`solve`/`save`/replay) rests on it.

It reports what it did, which is the honest thing for an iterative solver to do:

```
cad> solve
solved: 3 iters, residual 1.30e-7, 6 free coords, 6 equations
```

Scope is straight segments, circles, and circular arcs; splines and ellipses are
future work. `sketch close` emits the solved sketch as a `Shape` that feeds the
rest of the pipeline — `examples/sketch-to-part.cad` solves a right triangle
from rough guesses and extrudes it into a verified-closed solid.

---

## The throughline: the `std`-only constraint

Every section above has the same shape: a problem the field usually solves by
pulling in a big dependency, solved instead by a small, exact, legible in-tree
implementation. That was a deliberate design principle, not masochism
([`docs/DESIGN.md`](../DESIGN.md)):

> If a feature seems to need a crate, first ask whether a focused, well-tested
> in-tree implementation is small enough. It usually is — triangulation,
> matrices, braille rasterisation, JSON string escaping all fit in a few dozen
> lines.

The payoff is real: the kernel compiles offline, pulls nothing at build time, is
auditable end to end, has no supply chain to be compromised or to rot, and
embeds into any Rust program as one dependency-free crate. External *programs*
are permitted only at the edges where reimplementing them would be irresponsible
— `curl` for the AI bridge's TLS (the JSON reply is parsed by a ~100-line
`std`-only reader with full string-escape and surrogate handling, so not even
`jq` is needed) and `stty` for the TUI's raw mode. Even the `cad` binary carries
zero cargo dependencies.

The whole thing is locked down by **237 tests** — per-phase integration suites,
module unit tests, a doctest, and seeded **property tests** (a `std`-only PRNG
checks triangulation / boolean / CSG invariants across many randomized cases,
deterministically). CI gates `fmt --check`, `clippy -D warnings`, build, and
test on every push.

If you want to read one file to get the flavour, read
[`crates/cad-core/src/geom2d/boolean.rs`](../../crates/cad-core/src/geom2d/boolean.rs)
— the exact-integer arrangement is the clearest example of the whole philosophy:
pick the representation (an integer lattice) that makes the hard decisions exact,
and the fragility just isn't there to fight.
