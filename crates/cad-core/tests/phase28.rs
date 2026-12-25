// SPDX-License-Identifier: MIT
// Copyright 2026 Caliper CAD

//! Phase 28 — bad input errors instead of silently producing wrong geometry.
//!
//! Three hardening guarantees:
//!   * a solid generator (extrude/loft/sweep) that would build a non-manifold
//!     mesh from a self-intersecting or degenerate profile returns an error
//!     rather than an invalid "solid" that later corrupts a boolean/volume/STL;
//!   * a 2D inset that folds a concave region past its own width drops that
//!     contour (the module's documented "inset too large" contract) instead of
//!     returning a self-intersecting loop;
//!   * a self-intersecting profile never panics region classification.
//!
//! Valid concave profiles (which the ear clipper and the generators handle
//! correctly) must be entirely unaffected — these also pin that down.

use cad_core::geom2d::offset::{offset, JoinKind};
use cad_core::geom2d::{Contour, Shape};
use cad_core::geom3d;
use cad_core::math::Vec2;
use cad_core::skills::gear::involute_gear;

fn v(x: f64, y: f64) -> Vec2 {
    Vec2::new(x, y)
}

fn shape(pts: Vec<Vec2>) -> Shape {
    Shape::new(vec![Contour::new(pts, true)])
}

#[test]
fn extrude_rejects_degenerate_profiles() {
    // Duplicated consecutive vertex.
    let dup = shape(vec![
        v(0., 0.),
        v(40., 0.),
        v(40., 0.),
        v(40., 40.),
        v(0., 40.),
    ]);
    let err = geom3d::extrude(&dup, 10.0).unwrap_err().to_string();
    assert!(
        err.contains("non-manifold"),
        "duplicate-vertex profile should error, got: {err}"
    );

    // Zero-width spur (the boundary doubles back on itself).
    let spur = shape(vec![
        v(0., 0.),
        v(40., 0.),
        v(40., 40.),
        v(20., 40.),
        v(20., 20.),
        v(20., 40.),
        v(0., 40.),
    ]);
    assert!(
        geom3d::extrude(&spur, 10.0)
            .unwrap_err()
            .to_string()
            .contains("non-manifold"),
        "spur profile should error"
    );
}

#[test]
fn self_intersecting_profile_does_not_panic() {
    // A bowtie has ill-defined winding; it must surface as a clean error, never
    // a panic in region classification.
    let bow = shape(vec![v(0., 0.), v(10., 10.), v(10., 0.), v(0., 10.)]);
    assert!(geom3d::extrude(&bow, 5.0).is_err(), "bowtie should error");
}

#[test]
fn extrude_accepts_valid_concave_profiles() {
    // L, U, plus, star — all genuinely concave, all valid closed manifolds.
    let l = shape(vec![
        v(0., 0.),
        v(60., 0.),
        v(60., 20.),
        v(20., 20.),
        v(20., 60.),
        v(0., 60.),
    ]);
    let u = shape(vec![
        v(0., 0.),
        v(60., 0.),
        v(60., 60.),
        v(40., 60.),
        v(40., 20.),
        v(20., 20.),
        v(20., 60.),
        v(0., 60.),
    ]);
    for (name, s, area) in [("L", l, 2000.0), ("U", u, 2800.0)] {
        let m = geom3d::extrude(&s, 10.0).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert!(
            m.is_closed_manifold(),
            "{name} extrude is a closed manifold"
        );
        assert!(
            (m.signed_volume() - area * 10.0).abs() < 1.0,
            "{name} volume {} vs {}",
            m.signed_volume(),
            area * 10.0
        );
    }
}

#[test]
fn offset_drops_self_intersecting_fold() {
    // A C-shape: a small inset shrinks it cleanly, a large inset folds the slot
    // past its width. The fold used to return a self-intersecting contour with
    // positive area; it must now be dropped.
    let c = shape(vec![
        v(0., 0.),
        v(60., 0.),
        v(60., 20.),
        v(15., 20.),
        v(15., 40.),
        v(60., 40.),
        v(60., 60.),
        v(0., 60.),
    ]);
    // Small insets: one clean contour, not self-intersecting.
    for d in [-2.0, -5.0] {
        let r = offset(&c, d, JoinKind::Round, 32).unwrap();
        assert_eq!(r.contours.len(), 1, "inset {d} keeps one contour");
        assert!(
            !properly_self_intersects(&r.contours[0].points),
            "inset {d} is simple"
        );
    }
    // The folding inset is dropped rather than returned as junk.
    let folded = offset(&c, -8.0, JoinKind::Round, 32).unwrap();
    assert_eq!(
        folded.contours.len(),
        0,
        "a folding inset is dropped (inset-too-large contract)"
    );
}

#[test]
fn involute_gears_extrude_to_closed_solids() {
    // A dense involute flank clips the ear-clipper down to a near-collinear
    // sliver; the fallback must fan that remainder (not the whole polygon) so
    // the cap stays watertight. And a tooth straddling the ±π angle branch cut
    // must not place its tip/root points on the far side of the gear (a
    // self-touch). Several sizes, each with a bore, must extrude to a valid
    // closed manifold of positive volume.
    for teeth in [6usize, 8, 12, 17, 24, 40] {
        let profile = involute_gear(teeth, 2.0, 20.0).unwrap_or_else(|e| panic!("{teeth}T: {e}"));

        // No two distinct profile points may coincide (a self-touch would make
        // the profile non-simple).
        let p = &profile.points;
        let mut min_pair = f64::INFINITY;
        for i in 0..p.len() {
            for j in (i + 1)..p.len() {
                min_pair = min_pair.min((p[i] - p[j]).len());
            }
        }
        assert!(
            min_pair > 1e-3,
            "{teeth}T gear has near-coincident points (min pair {min_pair:.2e})"
        );

        let mut shape = Shape::from_contour(profile);
        shape.add_hole(Shape::circle(2.5, 48).contours.remove(0));
        let mesh = geom3d::extrude(&shape, 6.0).unwrap_or_else(|e| panic!("{teeth}T extrude: {e}"));
        assert!(
            mesh.is_closed_manifold(),
            "{teeth}T gear extrudes to a closed manifold"
        );
        assert!(
            mesh.signed_volume() > 0.0,
            "{teeth}T gear has positive volume"
        );
    }
}

#[test]
fn revolve_closes_axis_profiles_and_rejects_open_ones() {
    // Lathe profile: starts and ends on the axis, so it closes into a watertight
    // solid (bottom-pole fan, side skin, top-pole fan).
    let knob = [
        v(0., 0.),
        v(16., 0.),
        v(16., 4.),
        v(8., 7.),
        v(8., 22.),
        v(14., 26.),
        v(14., 30.),
        v(0., 30.),
    ];
    let m = geom3d::revolve(&knob, 64).expect("lathe profile revolves");
    assert!(
        m.is_closed_manifold(),
        "on-axis profile is a closed manifold"
    );
    assert!(
        m.signed_volume() > 0.0,
        "revolved solid has positive volume"
    );

    // A cone (apex on axis, base edge, back to axis) also closes.
    let cone = [v(0., 0.), v(10., 0.), v(0., 20.)];
    assert!(geom3d::revolve(&cone, 48).unwrap().is_closed_manifold());

    // An off-axis open profile is not a solid of revolution: surfaced as an error
    // rather than an un-capped shell.
    let tube = [v(10., 0.), v(10., 20.)];
    assert!(geom3d::revolve(&tube, 48).is_err(), "open rim must error");

    // Negative radius is rejected up front.
    assert!(geom3d::revolve(&[v(0., 0.), v(-5., 0.), v(0., 10.)], 16).is_err());
}

/// Mirror of the kernel's internal proper-crossing test, for the assertion above.
fn properly_self_intersects(pts: &[Vec2]) -> bool {
    let n = pts.len();
    for i in 0..n {
        let (a, b) = (pts[i], pts[(i + 1) % n]);
        for j in (i + 1)..n {
            if (i + 1) % n == j || (j + 1) % n == i {
                continue;
            }
            let (c, d) = (pts[j], pts[(j + 1) % n]);
            let d1 = (b - a).cross(c - a);
            let d2 = (b - a).cross(d - a);
            let d3 = (d - c).cross(a - c);
            let d4 = (d - c).cross(b - c);
            if ((d1 > 0.0) != (d2 > 0.0)) && ((d3 > 0.0) != (d4 > 0.0)) {
                return true;
            }
        }
    }
    false
}
