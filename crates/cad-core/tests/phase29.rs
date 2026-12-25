// SPDX-License-Identifier: MIT
// Copyright 2026 Caliper CAD

//! Phase 29 — kernel robustness: a closed-loop (off-axis) revolve profile forms
//! a genus-1 torus, while open chains and axis-pinching rings are rejected.
//!
//! Closure is signalled explicitly by repeating the first point (position alone
//! can't tell a closed ring from an open chain). The kernel wraps the minor loop
//! only for an explicitly-closed profile that does not touch the axis.

use cad_core::geom3d;
use cad_core::math::{Vec2, TAU};

fn v(x: f64, y: f64) -> Vec2 {
    Vec2::new(x, y)
}

/// A minor circle of radius `a` centered at radius `r` in the (radius, height)
/// profile plane — the classic torus cross-section. `cw` reverses the winding.
/// The first point is repeated at the end to signal an explicitly-closed ring.
fn torus_profile(r: f64, a: f64, n: usize, cw: bool) -> Vec<Vec2> {
    let mut pts: Vec<Vec2> = (0..n)
        .map(|i| {
            let t = TAU * (i as f64 / n as f64);
            v(r + a * t.cos(), a * t.sin())
        })
        .collect();
    if cw {
        pts.reverse();
    }
    pts.push(pts[0]); // explicit closure signal
    pts
}

#[test]
fn revolve_closed_loop_profile_is_a_torus() {
    let profile = torus_profile(20.0, 6.0, 48, false);
    let m = geom3d::revolve(&profile, 64).expect("closed-loop profile revolves into a torus");
    assert!(
        m.is_closed_manifold(),
        "torus is a closed 2-manifold (minor loop must be skinned closed)"
    );
    assert_eq!(
        m.euler_characteristic(),
        0,
        "a torus has genus 1 (Euler characteristic V - E + F = 0)"
    );
    assert!(
        m.signed_volume() > 0.0,
        "torus has positive enclosed volume, got {}",
        m.signed_volume()
    );
    // Pappus's theorem: V = (π a²)(2π r) = 2 π² r a².
    let expected = 2.0 * std::f64::consts::PI.powi(2) * 20.0 * 6.0 * 6.0;
    let rel = (m.signed_volume() - expected).abs() / expected;
    assert!(
        rel < 0.02,
        "torus volume {} vs {expected}",
        m.signed_volume()
    );
}

#[test]
fn revolve_cw_cross_section_is_normalized_outward() {
    // A clockwise ring would skin inside-out (negative volume); the torus path
    // normalizes winding so it still yields a valid, positive-volume solid.
    let profile = torus_profile(20.0, 6.0, 48, true);
    let m = geom3d::revolve(&profile, 64).expect("CW closed ring still revolves");
    assert!(m.is_closed_manifold(), "CW torus is a closed manifold");
    assert_eq!(m.euler_characteristic(), 0, "CW torus is genus 1");
    assert!(
        m.signed_volume() > 0.0,
        "CW torus normalized to positive volume, got {}",
        m.signed_volume()
    );
}

#[test]
fn revolve_rejects_open_off_axis_polyline() {
    // An OPEN off-axis polyline (>= 3 points, no repeated first point) must NOT
    // be auto-closed into a solid — it has open rims. (v1.16 regression guard.)
    let open = [v(1.0, 0.0), v(2.0, 1.0), v(1.5, 2.0)];
    assert!(
        geom3d::revolve(&open, 32).is_err(),
        "an open off-axis chain must error, not silently close"
    );
}

#[test]
fn revolve_rejects_axis_pinching_closed_ring() {
    // A closed ring whose interior row sits on the axis pinches the minor loop
    // at a pole: a degenerate pseudo-solid (odd Euler characteristic, inverted
    // volume). It must error — both when passed open and when explicitly closed.
    let diamond_open = [v(1.0, -1.0), v(0.0, 0.0), v(1.0, 1.0), v(2.0, 0.0)];
    assert!(
        geom3d::revolve(&diamond_open, 32).is_err(),
        "axis-pinching ring (open) must error"
    );
    let mut diamond_closed = diamond_open.to_vec();
    diamond_closed.push(diamond_open[0]); // explicit closure signal
    assert!(
        geom3d::revolve(&diamond_closed, 32).is_err(),
        "axis-pinching ring (closed) must error, not return an odd-genus pinch"
    );
}

#[test]
fn revolve_still_handles_lathe_and_cone() {
    // On-axis half-sections are unaffected: poles cap them, no wrap.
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
    assert!(m.is_closed_manifold(), "lathe is a closed manifold");
    assert!(m.signed_volume() > 0.0, "lathe has positive volume");

    // A closed half-section touching the axis (knob with first point repeated)
    // still reads as a lathe, not a torus.
    let mut knob_closed = knob.to_vec();
    knob_closed.push(knob[0]);
    let mc = geom3d::revolve(&knob_closed, 64).expect("closed lathe half-section revolves");
    assert!(
        mc.is_closed_manifold(),
        "closed lathe section is a manifold"
    );
    assert!((mc.signed_volume() - m.signed_volume()).abs() < 1.0);

    let cone = [v(0., 0.), v(10., 0.), v(0., 20.)];
    assert!(geom3d::revolve(&cone, 48).unwrap().is_closed_manifold());
}
