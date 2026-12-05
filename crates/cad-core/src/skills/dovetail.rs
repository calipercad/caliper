// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Caliper CAD

//! Dovetail / finger-jointed flat-pack box.
//!
//! Emits the five flat panels of a box — four interlocking sides plus a base —
//! laid out side-by-side as 2D laser-cut contours on a single `_cut` entity.
//! Mating edges carry complementary castellated "comb" joints: where one panel
//! protrudes a tab the adjacent panel is notched with a matching slot, so the
//! parts snap together at right angles. Tab/slot depth equals the material
//! thickness. Every parameter is defaulted, so a bare `skill dovetail_box`
//! yields valid, non-empty, closed-contour geometry.

use crate::args::Args;
use crate::error::Result;
use crate::geom2d::{Contour, Shape};
use crate::math::{Mat4, Vec2, Vec3};
use crate::scene::{Geometry, Scene};
use crate::skills::Skill;

pub struct DovetailBoxSkill;

impl Skill for DovetailBoxSkill {
    fn name(&self) -> &'static str {
        "dovetail_box"
    }
    fn summary(&self) -> &'static str {
        "Flat-pack box whose four sides interlock at the corners with finger joints, plus a base"
    }
    fn usage(&self) -> &'static str {
        "dovetail_box [width=120] [depth=80] [height=60] [thickness=3] [fingers=4] [name=<id>]"
    }

    fn run(&self, args: &Args, scene: &mut Scene) -> Result<String> {
        let width = args.f64_or("width", 120.0)?.max(10.0);
        let depth = args.f64_or("depth", 80.0)?.max(10.0);
        let height = args.f64_or("height", 60.0)?.max(10.0);
        let thickness = args.f64_or("thickness", 3.0)?.max(0.5);
        let fingers = args.usize_or("fingers", 4)?.max(2);
        let prefix = args.str_or("name", "dovetail").to_string();

        // One finger pitch for the whole box, so mating edges share a comb and
        // interlock cleanly. Derived from the smallest span / requested count,
        // but never so fine the tabs are thinner than the stock.
        let min_dim = width.min(depth).min(height);
        let finger = (min_dim / fingers as f64).max(thickness * 1.5);
        let nseg_w = odd_segments(width, finger);
        let nseg_d = odd_segments(depth, finger);
        let nseg_h = odd_segments(height, finger);

        // Base: tabs out on all four edges. Each edge mates a side's bottom slot.
        let base = panel(
            width,
            depth,
            [
                Edge::Tab(nseg_w), // bottom  <- back bottom
                Edge::Tab(nseg_d), // right   <- right bottom
                Edge::Tab(nseg_w), // top     <- front bottom
                Edge::Tab(nseg_d), // left    <- left bottom
            ],
            thickness,
        );
        // Front / back: tabs on both vertical corner edges, slot along the base.
        let front = panel(
            width,
            height,
            [
                Edge::Slot(nseg_w), // bottom -> base tab
                Edge::Tab(nseg_h),  // right  -> right panel slot
                Edge::Plain,        // top    (open rim)
                Edge::Tab(nseg_h),  // left   -> left panel slot
            ],
            thickness,
        );
        let back = front.clone();
        // Left / right: slots on both vertical corner edges (mate the side tabs).
        let left = panel(
            depth,
            height,
            [
                Edge::Slot(nseg_d), // bottom -> base tab
                Edge::Slot(nseg_h), // right  -> front/back tab
                Edge::Plain,        // top    (open rim)
                Edge::Slot(nseg_h), // left   -> front/back tab
            ],
            thickness,
        );
        let right = left.clone();

        // Lay the panels out in a non-overlapping row on the cut layer.
        let gap = (thickness * 3.0).max(8.0);
        let mut cut = Shape::new(Vec::new());
        let mut cursor = 0.0f64;
        let mut contours = 0usize;
        for mut s in [base, front, back, left, right] {
            let bb = s.bbox();
            s.transform(&Mat4::translation(Vec3::new(cursor - bb.min.x, 0.0, 0.0)));
            cursor += bb.width() + gap;
            contours += s.contours.len();
            cut.contours.append(&mut s.contours);
        }

        let cut_name = format!("{prefix}_cut");
        scene.add(cut_name.clone(), Geometry::Shape(cut));
        scene.set_attrs(Some(cut_name.as_str()), None, Some("cut".into()))?;

        Ok(format!(
            "dovetail_box '{prefix}': {contours} interlocking panels ({width}×{depth}×{height}mm, {thickness}mm stock), finger pitch ~{finger:.1}mm (cut)"
        ))
    }
}

/// How one edge of a panel is finished: a straight run, a protruding comb of
/// tabs, or an inset comb of slots. The count is the (odd) segment count, which
/// mating edges must share to interlock.
#[derive(Clone, Copy)]
enum Edge {
    Plain,
    Tab(usize),
    Slot(usize),
}

/// Segment count for an edge of length `len` at the given finger pitch, forced
/// odd (and ≥3) so the comb starts and ends flush on the baseline — corners
/// stay square.
fn odd_segments(len: f64, finger: f64) -> usize {
    let approx = (len / finger).round().max(1.0) as usize;
    let n = if approx.is_multiple_of(2) {
        approx + 1
    } else {
        approx
    };
    n.max(3)
}

/// Build one panel outline (CCW) of size `w`×`h` with the given per-edge combs,
/// ordered [bottom, right, top, left]. Tab/slot depth is `depth`.
fn panel(w: f64, h: f64, edges: [Edge; 4], depth: f64) -> Shape {
    // (start, end, outward normal) for each edge, traced counter-clockwise.
    let sides = [
        (Vec2::new(0.0, 0.0), Vec2::new(w, 0.0), Vec2::new(0.0, -1.0)), // bottom
        (Vec2::new(w, 0.0), Vec2::new(w, h), Vec2::new(1.0, 0.0)),      // right
        (Vec2::new(w, h), Vec2::new(0.0, h), Vec2::new(0.0, 1.0)),      // top
        (Vec2::new(0.0, h), Vec2::new(0.0, 0.0), Vec2::new(-1.0, 0.0)), // left
    ];
    let mut pts: Vec<Vec2> = Vec::new();
    for (i, (a, b, out_n)) in sides.iter().enumerate() {
        match edges[i] {
            Edge::Plain => append_dedup(&mut pts, &[*a, *b]),
            Edge::Tab(nseg) => {
                let seg = castellate(*a, *b, *out_n, depth, nseg, true);
                append_dedup(&mut pts, &seg);
            }
            Edge::Slot(nseg) => {
                let seg = castellate(*a, *b, *out_n, depth, nseg, false);
                append_dedup(&mut pts, &seg);
            }
        }
    }
    Shape::from_contour(Contour::new(dedup_closed(pts), true))
}

/// Castellated edge from `a` to `b` split into `nseg` segments. Odd-indexed
/// segments are "features": pushed out by `depth` along `out_normal` when
/// `feature_out` (tabs), or inset by `depth` (slots). A tab edge and a slot edge
/// sharing `nseg` are complementary, so they mesh when the box is folded up.
fn castellate(
    a: Vec2,
    b: Vec2,
    out_normal: Vec2,
    depth: f64,
    nseg: usize,
    feature_out: bool,
) -> Vec<Vec2> {
    let len = (b - a).len();
    if len < 1e-6 {
        return vec![a, b];
    }
    let dir = (b - a) / len;
    let sign = if feature_out { 1.0 } else { -1.0 };
    let off = out_normal.normalized() * (depth * sign);
    let nseg = nseg.max(3);
    let sl = len / nseg as f64;

    let mut out = Vec::with_capacity(nseg * 2);
    for j in 0..nseg {
        let s0 = a + dir * (sl * j as f64);
        let s1 = a + dir * (sl * (j + 1) as f64);
        if j % 2 == 1 {
            out.push(s0 + off);
            out.push(s1 + off);
        } else {
            out.push(s0);
            out.push(s1);
        }
    }
    out
}

/// Append points, skipping any that coincide with the current tail.
fn append_dedup(dst: &mut Vec<Vec2>, src: &[Vec2]) {
    for &p in src {
        if let Some(&last) = dst.last() {
            if (last - p).len() < 1e-6 {
                continue;
            }
        }
        dst.push(p);
    }
}

/// Drop a trailing point that duplicates the first (the loop is implicitly
/// closed).
fn dedup_closed(mut pts: Vec<Vec2>) -> Vec<Vec2> {
    if pts.len() > 1 {
        if let (Some(&first), Some(&last)) = (pts.first(), pts.last()) {
            if (first - last).len() < 1e-6 {
                pts.pop();
            }
        }
    }
    pts
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::{Geometry, Scene};

    fn run_default() -> Scene {
        let mut scene = Scene::new();
        let args = Args::default();
        DovetailBoxSkill.run(&args, &mut scene).unwrap();
        scene
    }

    #[test]
    fn runs_at_defaults_with_valid_geometry() {
        let scene = run_default();
        let ent = scene.get("dovetail_cut").expect("cut entity");
        assert_eq!(ent.role.as_deref(), Some("cut"));
        let Geometry::Shape(shape) = &ent.geom else {
            panic!("dovetail_box is a flat 2D shape");
        };
        // Five panels, each a single closed outline.
        assert_eq!(shape.contours.len(), 5, "five laid-out panels");
        assert!(!shape.is_empty(), "non-empty geometry");
        for c in &shape.contours {
            assert!(c.closed, "panel outlines are closed");
            assert!(c.points.len() >= 4, "panel outline is a real polygon");
            assert!(c.area() > 0.0, "panel outline encloses area");
        }
        // Sensible, finite, non-degenerate bounding box.
        let bb = shape.bbox();
        assert!(bb.width() > 0.0 && bb.height() > 0.0, "positive extent");
        assert!(bb.width().is_finite() && bb.height().is_finite());
        // Panels are laid out in a row, so the strip is wider than one panel.
        assert!(bb.width() > 120.0, "panels laid out side-by-side");
    }

    #[test]
    fn corner_edges_interlock() {
        // A front/back vertical edge (tabs) and a left/right vertical edge
        // (slots) share the same segment count, so they are complementary.
        let finger = 60.0_f64 / 4.0;
        let nseg = odd_segments(60.0, finger);
        let tab = castellate(
            Vec2::new(0.0, 0.0),
            Vec2::new(0.0, 60.0),
            Vec2::new(1.0, 0.0),
            3.0,
            nseg,
            true,
        );
        let slot = castellate(
            Vec2::new(0.0, 0.0),
            Vec2::new(0.0, 60.0),
            Vec2::new(1.0, 0.0),
            3.0,
            nseg,
            false,
        );
        assert_eq!(tab.len(), slot.len(), "same comb resolution");
        // Where the tab protrudes (+x) the slot is inset (−x): complementary.
        let protrudes = tab.iter().any(|p| p.x > 0.5);
        let insets = slot.iter().any(|p| p.x < -0.5);
        assert!(protrudes && insets, "tabs and slots are opposite");
    }
}
