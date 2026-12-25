// SPDX-License-Identifier: MIT
// Copyright 2026 Caliper CAD

//! Phase 27 — CSG robustness coverage: off-origin, obliquely rotated, and
//! sub-millimetre booleans.
//!
//! These lock in the kernel's real precision envelope for realistic CAD work.
//! A boolean of two operands is invariant under a rigid motion applied to both,
//! so a cut performed off-origin (up to ~100 m) or after an arbitrary rotation
//! must stay a closed manifold and agree in volume with the same cut at the
//! origin. `signed_volume` is itself measured in world coordinates, so the
//! agreement tolerance necessarily loosens as the geometry moves away from the
//! origin — the bounds here (1e-3 relative) hold comfortably across the range a
//! part is ever modelled in, and guard against a regression in the classifier
//! epsilon or the arrangement that would break a well-placed boolean.

use cad_core::geom3d::{csg, Mesh};
use cad_core::math::{Mat4, Vec3};

fn block_and_drill(block: f64, bore_r: f64, bore_len: f64) -> (Mesh, Mesh) {
    let mut b = Mesh::cuboid(block, block, block);
    b.center_origin();
    let mut d = Mesh::cylinder(bore_r, bore_len, 48);
    d.center_origin();
    (b, d)
}

fn rel_err(v: f64, reference: f64) -> f64 {
    if reference.abs() > 1e-12 {
        (v - reference).abs() / reference.abs()
    } else {
        (v - reference).abs()
    }
}

#[test]
fn difference_is_stable_when_translated_far_from_origin() {
    let (block, drill) = block_and_drill(40.0, 8.0, 60.0);
    let base = csg::difference(&block, &drill).expect("origin difference");
    assert!(base.is_closed_manifold(), "origin cut is a closed manifold");
    let base_vol = base.signed_volume();
    assert!(
        base_vol > 0.0,
        "origin cut has outward normals / positive volume"
    );

    // A shared translation (up to 100 m, a generous ceiling for a part in mm)
    // must not change the result.
    for off in [1e2, 1e3, 1e4, 1e5] {
        let t = Mat4::translation(Vec3::new(off, off, off));
        let mut b2 = block.clone();
        b2.transform(&t);
        let mut d2 = drill.clone();
        d2.transform(&t);
        let far = csg::difference(&b2, &d2).unwrap_or_else(|e| panic!("offset {off:e}: {e}"));
        assert!(
            far.is_closed_manifold(),
            "cut stays a closed manifold at offset {off:e}"
        );
        let err = rel_err(far.signed_volume(), base_vol);
        assert!(
            err < 1e-3,
            "offset {off:e}: volume {} drifts {err:.3e} from origin {base_vol}",
            far.signed_volume()
        );
    }
}

#[test]
fn difference_is_stable_under_oblique_rotation_and_offset() {
    let (block, drill) = block_and_drill(40.0, 8.0, 60.0);
    let base_vol = csg::difference(&block, &drill)
        .expect("origin difference")
        .signed_volume();

    // Non-axis-aligned normals are where an absolute classifier epsilon is most
    // stressed; a rigid rotation (optionally with offset) keeps volume invariant.
    let r = Mat4::rotation_z(0.83).mul(&Mat4::rotation_y(0.61).mul(&Mat4::rotation_x(0.37)));
    for off in [0.0, 1e2, 1e3, 1e5] {
        let m = Mat4::translation(Vec3::new(off, off * 0.5, off * 0.3)).mul(&r);
        let mut b2 = block.clone();
        b2.transform(&m);
        let mut d2 = drill.clone();
        d2.transform(&m);
        let far = csg::difference(&b2, &d2).unwrap_or_else(|e| panic!("rot offset {off:e}: {e}"));
        assert!(
            far.is_closed_manifold(),
            "rotated cut stays a closed manifold at offset {off:e}"
        );
        let err = rel_err(far.signed_volume().abs(), base_vol);
        assert!(
            err < 1e-3,
            "rot offset {off:e}: volume drifts {err:.3e} from origin {base_vol}"
        );
    }
}

#[test]
fn difference_is_stable_for_submillimetre_features() {
    // A 0.4 mm cube bored by a 0.08 mm-radius hole, placed up to 1 m out.
    let (block, drill) = block_and_drill(0.4, 0.08, 0.6);
    let base = csg::difference(&block, &drill).expect("sub-mm origin difference");
    assert!(
        base.is_closed_manifold(),
        "sub-mm origin cut is a closed manifold"
    );
    let base_vol = base.signed_volume();
    assert!(base_vol > 0.0, "sub-mm cut has positive volume");

    for off in [1.0, 1e1, 1e2, 1e3] {
        let t = Mat4::translation(Vec3::new(off, off, off));
        let mut b2 = block.clone();
        b2.transform(&t);
        let mut d2 = drill.clone();
        d2.transform(&t);
        let far =
            csg::difference(&b2, &d2).unwrap_or_else(|e| panic!("sub-mm offset {off:e}: {e}"));
        assert!(
            far.is_closed_manifold(),
            "sub-mm cut stays a closed manifold at offset {off:e}"
        );
        let err = rel_err(far.signed_volume(), base_vol);
        assert!(
            err < 1e-3,
            "sub-mm offset {off:e}: volume drifts {err:.3e} from origin {base_vol}"
        );
    }
}

#[test]
fn boolean_inclusion_exclusion_holds() {
    // |A ∪ B| = |A| + |B| − |A ∩ B| for two overlapping origin-centred boxes,
    // and all three results are valid closed solids.
    let mut a = Mesh::cuboid(30.0, 30.0, 30.0);
    a.center_origin();
    let mut b = Mesh::cuboid(20.0, 20.0, 60.0);
    b.center_origin();

    let u = csg::union(&a, &b).expect("union");
    let d = csg::difference(&a, &b).expect("difference");
    let i = csg::intersection(&a, &b).expect("intersection");
    for (m, name) in [(&u, "union"), (&d, "difference"), (&i, "intersection")] {
        assert!(m.is_closed_manifold(), "{name} is a closed manifold");
        assert!(m.signed_volume() > 0.0, "{name} has positive volume");
    }
    let va = a.signed_volume();
    let vb = b.signed_volume();
    let err = (u.signed_volume() - (va + vb - i.signed_volume())).abs() / u.signed_volume();
    assert!(err < 1e-2, "inclusion-exclusion holds (rel err {err:.3e})");
}
