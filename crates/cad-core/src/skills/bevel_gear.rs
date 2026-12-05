// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Caliper CAD

//! Parametric straight-cut bevel (conical) gear.
//!
//! A faithful spherical-involute bevel tooth is out of scope here; this skill
//! builds a well-defined *simplified* straight-cut bevel: trapezoidal teeth laid
//! on a pitch cone, i.e. a toothed frustum with a through bore. The large (back)
//! end sits at `z = 0` and the small (front) end at `z = face_width·cos γ`; the
//! front ring is a uniform scale of the back ring, so skinning the two rings
//! yields the conical toothed flank. Caps and walls follow the extruder's layout
//! (one shared ring per end, per-loop walls) so the result is always a watertight
//! closed manifold — genus 0 solid, or genus 1 when a bore is cut.
//!
//! Robustness is preferred over tooth fidelity: the tooth is a plain radial
//! trapezoid (root land → rising flank → tip land → falling flank), which keeps
//! the whole gear a clean 2-manifold at every parameter setting.

use crate::args::Args;
use crate::error::{CadError, Result};
use crate::geom3d::{triangulate_with_holes, Mesh};
use crate::math::{deg, rad, Vec2, Vec3, TAU};
use crate::scene::{Geometry, Scene};
use crate::skills::Skill;

pub struct BevelGearSkill;

impl Skill for BevelGearSkill {
    fn name(&self) -> &'static str {
        "bevel_gear"
    }
    fn summary(&self) -> &'static str {
        "Straight-cut bevel (conical) gear — toothed frustum solid"
    }
    fn usage(&self) -> &'static str {
        "bevel_gear [teeth=16] [module=2] [pitch_radius=<mm>] [face_width=8] [pitch_angle=45] [bore=5] [seg_bore=48] [name=<id>]"
    }

    fn run(&self, args: &Args, scene: &mut Scene) -> Result<String> {
        let teeth = args.usize_or("teeth", 16)?;
        if teeth < 4 {
            return Err(CadError::Arg("bevel_gear needs teeth>=4".into()));
        }
        let module = args.f64_or("module", 2.0)?;
        // A `pitch_radius` overrides the module (pitch radius = module·teeth/2).
        let r_pitch = match args.get_str("pitch_radius") {
            Some(_) => args.f64("pitch_radius")?,
            None => module * teeth as f64 / 2.0,
        };
        if r_pitch <= 0.0 {
            return Err(CadError::Arg(
                "bevel_gear needs a positive pitch radius".into(),
            ));
        }
        let m = 2.0 * r_pitch / teeth as f64; // effective module

        let face_width = args.f64_or("face_width", 8.0)?;
        if face_width <= 0.0 {
            return Err(CadError::Arg("bevel_gear needs face_width>0".into()));
        }
        let pitch_angle = args.f64_or("pitch_angle", 45.0)?;
        if pitch_angle <= 0.0 || pitch_angle >= 90.0 {
            return Err(CadError::Arg(
                "bevel_gear needs 0 < pitch_angle < 90 (degrees)".into(),
            ));
        }
        let bore = args.f64_or("bore", 5.0)?;
        let seg_bore = args.usize_or("seg_bore", 48)?.max(8);

        let gamma = rad(pitch_angle);
        // Pitch-cone geometry: outer cone distance A_o = r_pitch / sin γ, and the
        // face spans the cone from A_o back toward the apex by `face_width`.
        let cone_dist = r_pitch / gamma.sin();
        let inner_dist = cone_dist - face_width;
        if inner_dist <= cone_dist * 1e-3 {
            return Err(CadError::Geometry(
                "bevel_gear face_width too large for this pitch cone (reduce face_width)".into(),
            ));
        }
        let scale = inner_dist / cone_dist; // front (small-end) scale factor
        let height = face_width * gamma.cos(); // axial rise back → front

        // Tooth radii at the back (large) end: addendum = m, dedendum = 1.25·m.
        let r_tip = r_pitch + m;
        let r_root = r_pitch - 1.25 * m;
        if r_root <= 0.0 {
            return Err(CadError::Geometry(
                "bevel_gear geometry degenerate (increase teeth or module)".into(),
            ));
        }

        // Back and front toothed outer loops (CCW). The front ring is a uniform
        // scale of the back ring, so vertex i corresponds across the two ends.
        let outer_back = bevel_tooth_ring(teeth, r_root, r_tip);
        let outer_front: Vec<Vec2> = outer_back.iter().map(|&p| p * scale).collect();

        // Optional central bore (CW loop → a hole). It is a straight cylinder, so
        // the same loop is used at both ends; it must clear the small end.
        let r_bore = bore / 2.0;
        let bore_loop: Option<Vec<Vec2>> = if r_bore > 0.0 {
            if r_bore >= r_root * scale {
                return Err(CadError::Geometry(
                    "bevel_gear bore too large for the small end (reduce bore)".into(),
                ));
            }
            Some(cw_circle(r_bore, seg_bore))
        } else {
            None
        };

        let mesh = build_bevel_mesh(&outer_back, &outer_front, bore_loop.as_deref(), height)?;

        let name = args.name().unwrap_or_else(|| scene.auto_name("bevel_gear"));
        let manifold = mesh.is_closed_manifold();
        scene.add(name.clone(), Geometry::Mesh(mesh));
        Ok(format!(
            "bevel_gear '{name}': {teeth}T module {m:.3}, pitch Ø{:.2}, cone {:.1}° → frustum {:.1}mm tall{}",
            r_pitch * 2.0,
            deg(gamma),
            height,
            if manifold { "" } else { " (non-manifold!)" },
        ))
    }
}

/// A simplified straight-cut bevel tooth ring at one end, centred on the origin
/// in CCW order. Each of `teeth` teeth is a radial trapezoid: a root land, a
/// rising flank to the tip land (`r_tip`) and a falling flank back to the root
/// land (`r_root`). Four points per tooth, so both ends share the same count.
fn bevel_tooth_ring(teeth: usize, r_root: f64, r_tip: f64) -> Vec<Vec2> {
    let tooth_ang = TAU / teeth as f64;
    let root_half = 0.18 * tooth_ang; // half the root (valley) land
    let tip_half = 0.25 * tooth_ang; // half the tip land
    let mut pts: Vec<Vec2> = Vec::with_capacity(teeth * 4);
    for k in 0..teeth {
        let phi = k as f64 * tooth_ang; // valley centre
        let tip_c = phi + tooth_ang / 2.0; // tooth (tip) centre
        pts.push(Vec2::from_angle(phi + root_half, r_root)); // valley → rising flank
        pts.push(Vec2::from_angle(tip_c - tip_half, r_tip)); // top of rising flank
        pts.push(Vec2::from_angle(tip_c + tip_half, r_tip)); // end of tip land
        pts.push(Vec2::from_angle(phi + tooth_ang - root_half, r_root)); // falling flank → valley
    }
    pts
}

/// A clockwise circle of `seg` points (hole winding for the extruder layout).
fn cw_circle(r: f64, seg: usize) -> Vec<Vec2> {
    (0..seg)
        .map(|i| Vec2::from_angle(-TAU * i as f64 / seg as f64, r))
        .collect()
}

/// Skin the back ring (at `z = 0`) to the front ring (at `z = height`) into a
/// watertight toothed frustum. `outer_back`/`outer_front` are matching-length
/// CCW outer loops; `bore` is an optional CW hole loop (constant across the
/// height). Mirrors the extruder: one shared vertex ring per end, caps from the
/// hole-bridged triangulation, and one wall span per loop.
fn build_bevel_mesh(
    outer_back: &[Vec2],
    outer_front: &[Vec2],
    bore: Option<&[Vec2]>,
    height: f64,
) -> Result<Mesh> {
    let holes_back: Vec<&[Vec2]> = bore.iter().copied().collect();
    let (ring_back, tris_back) = triangulate_with_holes(outer_back, &holes_back)?;
    let (ring_front, tris_front) = triangulate_with_holes(outer_front, &holes_back)?;

    let mut mesh = Mesh::new();

    // Shared bottom (back, z=0) and top (front, z=height) vertex rings. Both
    // rings lay out the outer loop first, then the bore loop — matching spans.
    let b0 = mesh.verts.len();
    for &p in &ring_back {
        mesh.verts.push(Vec3::new(p.x, p.y, 0.0));
    }
    let t0 = mesh.verts.len();
    for &p in &ring_front {
        mesh.verts.push(Vec3::new(p.x, p.y, height));
    }

    // Caps: back faces -Z (reversed winding), front faces +Z.
    for t in &tris_back {
        mesh.tris.push([b0 + t[0], b0 + t[2], b0 + t[1]]);
    }
    for t in &tris_front {
        mesh.tris.push([t0 + t[0], t0 + t[1], t0 + t[2]]);
    }

    // Walls, one contiguous span per loop (outer, then the bore). The CCW outer
    // span yields outward walls; the CW bore span yields inward walls.
    let mut start = 0usize;
    push_wall(&mut mesh, b0, t0, start, outer_back.len());
    start += outer_back.len();
    if let Some(bore) = bore {
        push_wall(&mut mesh, b0, t0, start, bore.len());
    }

    // Defensive: ensure outward orientation (positive enclosed volume).
    if mesh.signed_volume() < 0.0 {
        for tri in &mut mesh.tris {
            tri.swap(1, 2);
        }
    }
    Ok(mesh)
}

/// Emit the side-wall quads for one loop occupying `[start, start+len)` inside
/// the shared bottom (`b0`) and top (`t0`) rings.
fn push_wall(mesh: &mut Mesh, b0: usize, t0: usize, start: usize, len: usize) {
    if len < 2 {
        return;
    }
    for i in 0..len {
        let ni = (i + 1) % len;
        let bi = b0 + start + i;
        let bni = b0 + start + ni;
        let ti = t0 + start + i;
        let tni = t0 + start + ni;
        mesh.tris.push([bi, bni, tni]);
        mesh.tris.push([bi, tni, ti]);
    }
}
