// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Caliper CAD

//! Phase 24 (roadmap v1.13): hollow sweep — a profile with a bore sweeps as a
//! tube. A straight hollow tube is a prism of the annulus (volume anchor) and a
//! genus-1 (Euler characteristic 0) closed manifold; a bent one stays genus-1; a
//! solid (no-hole) profile still sweeps to a genus-0 solid.

use cad_core::geom2d::Shape;
use cad_core::geom3d;
use cad_core::math::Vec2;

/// An annulus: an outer disk of radius `ro` with a concentric bore of radius `ri`.
fn annulus(ro: f64, ri: f64, seg: usize) -> Shape {
    let mut s = Shape::circle(ro, seg);
    s.contours.push(Shape::circle(ri, seg).contours.remove(0));
    s
}

#[test]
fn hollow_straight_tube_is_genus_1() {
    let (ro, ri, len) = (10.0, 6.0, 40.0);
    let m = geom3d::sweep(
        &annulus(ro, ri, 48),
        &[Vec2::new(0.0, 0.0), Vec2::new(len, 0.0)],
    )
    .unwrap();
    assert!(m.is_closed_manifold(), "hollow tube is closed");
    assert_eq!(m.euler_characteristic(), 0, "genus 1 (one bore)");
    // A straight sweep is a prism of the annulus: volume = annulus_area * len.
    let a_out = Shape::circle(ro, 48).contours[0].area();
    let a_in = Shape::circle(ri, 48).contours[0].area();
    let v = m.signed_volume();
    assert!(
        (v - (a_out - a_in) * len).abs() < 1e-6,
        "annulus-prism volume, got {v}"
    );
}

#[test]
fn hollow_bent_tube_is_genus_1() {
    let m = geom3d::sweep(
        &annulus(8.0, 5.0, 32),
        &[
            Vec2::new(0.0, 0.0),
            Vec2::new(30.0, 0.0),
            Vec2::new(30.0, 30.0),
        ],
    )
    .unwrap();
    assert!(m.is_closed_manifold(), "bent hollow tube is closed");
    assert_eq!(m.euler_characteristic(), 0, "genus 1");
    assert!(m.signed_volume() > 0.0);
}

#[test]
fn solid_profile_still_genus_0() {
    let m = geom3d::sweep(
        &Shape::circle(5.0, 24),
        &[Vec2::new(0.0, 0.0), Vec2::new(20.0, 0.0)],
    )
    .unwrap();
    assert!(m.is_closed_manifold());
    assert_eq!(m.euler_characteristic(), 2, "no bore → genus 0");
}
