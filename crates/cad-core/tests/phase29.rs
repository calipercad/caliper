// SPDX-License-Identifier: MIT
// Copyright 2026 Caliper CAD

//! Phase 29 — kernel robustness: a closed-loop (off-axis) revolve profile forms
//! a genus-1 torus, not a silently-open shell.

use cad_core::geom3d;
use cad_core::math::{Vec2, TAU};

fn v(x: f64, y: f64) -> Vec2 {
    Vec2::new(x, y)
}

/// A minor circle of radius `a` centered at radius `r` in the (radius, height)
/// profile plane — the classic torus cross-section. Returned without a
/// duplicated closing point (how a closed `Contour` stores its points).
fn torus_profile(r: f64, a: f64, n: usize) -> Vec<Vec2> {
    (0..n)
        .map(|i| {
            let t = TAU * (i as f64 / n as f64);
            v(r + a * t.cos(), a * t.sin())
        })
        .collect()
}

#[test]
fn revolve_closed_loop_profile_is_a_torus() {
    let profile = torus_profile(20.0, 6.0, 48);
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
