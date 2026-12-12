// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Caliper CAD

//! Phase 26 (roadmap v1.15): 3D sweep paths — helix. A profile swept along a
//! helical path (rotation-minimizing / parallel-transport frame) makes springs
//! and coils. A solid profile → genus 0; an annulus (bored) profile → genus 1; a
//! low-pitch square coil stays a closed manifold (the frame doesn't collapse);
//! degenerate helix args error.

use cad_core::geom2d::Shape;
use cad_core::geom3d;
use cad_core::math::Vec2;
use cad_core::scene::Geometry;
use cad_core::Interpreter;

fn annulus(ro: f64, ri: f64, seg: usize) -> Shape {
    let mut s = Shape::circle(ro, seg);
    s.contours.push(Shape::circle(ri, seg).contours.remove(0));
    s
}

#[test]
fn solid_spring_is_closed_genus_0() {
    let path = geom3d::helix(20.0, 8.0, 3.0, 48).unwrap();
    let m = geom3d::sweep(&Shape::circle(3.0, 20), &path).unwrap();
    assert!(m.is_closed_manifold(), "solid spring is closed");
    assert_eq!(
        m.euler_characteristic(),
        2,
        "genus 0 (open helix, solid profile)"
    );
    assert!(m.signed_volume() > 0.0, "outward normals");
}

#[test]
fn hollow_spring_is_genus_1() {
    let path = geom3d::helix(20.0, 8.0, 3.0, 48).unwrap();
    let m = geom3d::sweep(&annulus(4.0, 2.0, 24), &path).unwrap();
    assert!(m.is_closed_manifold(), "hollow spring is closed");
    assert_eq!(m.euler_characteristic(), 0, "genus 1 (bore runs the coil)");
}

#[test]
fn square_profile_low_pitch_stays_manifold() {
    // Sanity: the transport frame doesn't collapse/twist into self-intersection.
    let path = geom3d::helix(15.0, 3.0, 2.0, 64).unwrap();
    let sq = Shape::polyline(
        vec![
            Vec2::new(-1.5, -1.5),
            Vec2::new(1.5, -1.5),
            Vec2::new(1.5, 1.5),
            Vec2::new(-1.5, 1.5),
        ],
        true,
    );
    let m = geom3d::sweep(&sq, &path).unwrap();
    assert!(
        m.is_closed_manifold(),
        "square-profile coil is a closed manifold"
    );
    assert_eq!(m.euler_characteristic(), 2);
}

#[test]
fn helix_arg_validation() {
    assert!(geom3d::helix(0.0, 8.0, 3.0, 48).is_err(), "radius > 0");
    assert!(geom3d::helix(20.0, 8.0, 0.0, 48).is_err(), "turns > 0");
}

#[test]
fn script_helix_sweep() {
    let mut it = Interpreter::new();
    it.exec_line("circle 3 name=wire").unwrap();
    let out = it
        .exec_line("sweep wire helix radius=20 pitch=8 turns=3 name=spring")
        .unwrap();
    assert!(out.contains("swept"), "got: {out}");
    match &it.scene.get("spring").unwrap().geom {
        Geometry::Mesh(m) => {
            assert!(m.is_closed_manifold(), "scripted spring is closed");
            assert!(m.signed_volume() > 0.0);
        }
        _ => panic!("helix sweep should produce a mesh"),
    }
}
