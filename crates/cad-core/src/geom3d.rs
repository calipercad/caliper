// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Caliper CAD

//! 3D geometry: triangle meshes, solid primitives and extrusion.

pub mod bevel;
pub mod csg;
pub mod section;

use crate::bbox::Aabb3;
use crate::error::{CadError, Result};
use crate::geom2d::Shape;
use crate::math::{Mat4, Vec2, Vec3, EPS, TAU};

/// A triangle mesh. Faces index into `verts` and are wound counter-clockwise
/// when viewed from outside (right-hand-rule outward normals).
#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub verts: Vec<Vec3>,
    pub tris: Vec<[usize; 3]>,
}

impl Mesh {
    pub fn new() -> Self {
        Mesh::default()
    }

    pub fn bbox(&self) -> Aabb3 {
        let mut b = Aabb3::empty();
        for &v in &self.verts {
            b.expand(v);
        }
        b
    }

    pub fn transform(&mut self, m: &Mat4) {
        for v in &mut self.verts {
            *v = m.apply_point(*v);
        }
    }

    pub fn center_origin(&mut self) {
        let c = self.bbox().center();
        self.transform(&Mat4::translation(-c));
    }

    /// Merge another mesh into this one (a naive boolean-free union — the two
    /// solids simply coexist; useful for assemblies and multi-part prints).
    pub fn append(&mut self, other: &Mesh) {
        let base = self.verts.len();
        self.verts.extend_from_slice(&other.verts);
        for t in &other.tris {
            self.tris.push([t[0] + base, t[1] + base, t[2] + base]);
        }
    }

    /// Geometric normal of a face.
    pub fn face_normal(&self, t: [usize; 3]) -> Vec3 {
        let a = self.verts[t[0]];
        let b = self.verts[t[1]];
        let c = self.verts[t[2]];
        (b - a).cross(c - a).normalized()
    }

    /// Unique undirected edges, for wireframe rendering.
    pub fn edges(&self) -> Vec<(usize, usize)> {
        use std::collections::HashSet;
        let mut set = HashSet::new();
        for t in &self.tris {
            for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                let e = if a < b { (a, b) } else { (b, a) };
                set.insert(e);
            }
        }
        set.into_iter().collect()
    }

    /// Feature edges for a clean wireframe: boundary edges plus creases where
    /// the two adjacent faces meet at more than `angle_deg`. This drops the
    /// interior diagonals of flat quads and cap fans, so cylinders and boxes
    /// render as crisp silhouettes rather than triangle soup.
    pub fn feature_edges(&self, angle_deg: f64) -> Vec<(usize, usize)> {
        use std::collections::HashMap;
        let cos_thresh = angle_deg.to_radians().cos();
        let mut map: HashMap<(usize, usize), Vec<usize>> = HashMap::new();
        for (fi, t) in self.tris.iter().enumerate() {
            for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                let e = if a < b { (a, b) } else { (b, a) };
                map.entry(e).or_default().push(fi);
            }
        }
        let mut out = Vec::new();
        for (edge, faces) in map {
            let keep = if faces.len() < 2 {
                true // boundary/naked edge
            } else {
                let n0 = self.face_normal(self.tris[faces[0]]);
                let n1 = self.face_normal(self.tris[faces[1]]);
                n0.dot(n1) < cos_thresh // crease sharper than threshold
            };
            if keep {
                out.push(edge);
            }
        }
        out
    }

    pub fn triangle_count(&self) -> usize {
        self.tris.len()
    }

    // ---- primitives --------------------------------------------------------

    /// Axis-aligned box with one corner at the origin.
    pub fn cuboid(w: f64, d: f64, h: f64) -> Mesh {
        let mut m = Mesh::new();
        let v = [
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(w, 0.0, 0.0),
            Vec3::new(w, d, 0.0),
            Vec3::new(0.0, d, 0.0),
            Vec3::new(0.0, 0.0, h),
            Vec3::new(w, 0.0, h),
            Vec3::new(w, d, h),
            Vec3::new(0.0, d, h),
        ];
        m.verts.extend_from_slice(&v);
        // each face CCW from outside
        let quad = |m: &mut Mesh, a, b, c, d| {
            m.tris.push([a, b, c]);
            m.tris.push([a, c, d]);
        };
        quad(&mut m, 0, 3, 2, 1); // bottom (-z)
        quad(&mut m, 4, 5, 6, 7); // top (+z)
        quad(&mut m, 0, 1, 5, 4); // front (-y)
        quad(&mut m, 2, 3, 7, 6); // back (+y)
        quad(&mut m, 1, 2, 6, 5); // right (+x)
        quad(&mut m, 3, 0, 4, 7); // left (-x)
        m
    }

    /// Cylinder along +Z, base centered at origin.
    pub fn cylinder(r: f64, h: f64, seg: usize) -> Mesh {
        let seg = seg.max(3);
        let mut m = Mesh::new();
        // ring vertices bottom then top
        for lvl in 0..2 {
            let z = if lvl == 0 { 0.0 } else { h };
            for i in 0..seg {
                let a = TAU * (i as f64 / seg as f64);
                m.verts.push(Vec3::new(a.cos() * r, a.sin() * r, z));
            }
        }
        let bc = m.verts.len();
        m.verts.push(Vec3::new(0.0, 0.0, 0.0)); // bottom center
        let tc = m.verts.len();
        m.verts.push(Vec3::new(0.0, 0.0, h)); // top center
        for i in 0..seg {
            let n = (i + 1) % seg;
            let b0 = i;
            let b1 = n;
            let t0 = seg + i;
            let t1 = seg + n;
            // side
            m.tris.push([b0, b1, t1]);
            m.tris.push([b0, t1, t0]);
            // bottom cap (-z, wind so normal points down)
            m.tris.push([bc, b1, b0]);
            // top cap (+z)
            m.tris.push([tc, t0, t1]);
        }
        m
    }

    /// Cone along +Z, base centered at origin, apex at (0,0,h).
    pub fn cone(r: f64, h: f64, seg: usize) -> Mesh {
        let seg = seg.max(3);
        let mut m = Mesh::new();
        for i in 0..seg {
            let a = TAU * (i as f64 / seg as f64);
            m.verts.push(Vec3::new(a.cos() * r, a.sin() * r, 0.0));
        }
        let apex = m.verts.len();
        m.verts.push(Vec3::new(0.0, 0.0, h));
        let center = m.verts.len();
        m.verts.push(Vec3::new(0.0, 0.0, 0.0));
        for i in 0..seg {
            let n = (i + 1) % seg;
            m.tris.push([i, n, apex]); // side
            m.tris.push([center, n, i]); // base
        }
        m
    }

    /// UV sphere centered at origin.
    pub fn sphere(r: f64, seg: usize) -> Mesh {
        let seg = seg.max(4);
        let rings = (seg / 2).max(2);
        let mut m = Mesh::new();
        for j in 0..=rings {
            let v = j as f64 / rings as f64;
            let phi = v * std::f64::consts::PI; // 0..pi
            let (sp, cp) = phi.sin_cos();
            for i in 0..=seg {
                let u = i as f64 / seg as f64;
                let theta = u * TAU;
                let (st, ct) = theta.sin_cos();
                m.verts.push(Vec3::new(r * sp * ct, r * sp * st, r * cp));
            }
        }
        let stride = seg + 1;
        for j in 0..rings {
            for i in 0..seg {
                let a = j * stride + i;
                let b = a + stride;
                m.tris.push([a, b, a + 1]);
                m.tris.push([a + 1, b, b + 1]);
            }
        }
        m
    }

    // ---- topology checks ---------------------------------------------------

    /// Map every vertex index to a canonical representative index after
    /// snap-deduping coincident vertices on a grid ~1e-6 of the extent. This is
    /// what makes the shared cap/wall ring vertices (which appear once in
    /// `verts` but are referenced by both caps and walls) count as a single
    /// topological vertex.
    pub(crate) fn canonical_index_map(&self) -> Vec<usize> {
        use std::collections::HashMap;
        let n = self.verts.len();
        let mut canon = vec![0usize; n];
        if n == 0 {
            return canon;
        }
        let bb = self.bbox();
        let sz = bb.size();
        let ext = sz.x.max(sz.y).max(sz.z).max(1.0);
        let grid = (ext * 1e-6).max(EPS);
        let inv = 1.0 / grid;
        let mut map: HashMap<(i64, i64, i64), usize> = HashMap::new();
        for (i, &v) in self.verts.iter().enumerate() {
            // Quantize relative to the bbox min so the grid origin is stable.
            let rep = *map.entry(snap_key(v - bb.min, inv)).or_insert(i);
            canon[i] = rep;
        }
        canon
    }

    /// A closed orientable 2-manifold: every undirected edge is shared by
    /// exactly two oppositely-wound triangles. Vertices are snap-deduped first
    /// so the single shared ring welds caps to walls.
    pub fn is_closed_manifold(&self) -> bool {
        use std::collections::HashMap;
        if self.tris.is_empty() {
            return false;
        }
        let canon = self.canonical_index_map();
        let mut dir: HashMap<(usize, usize), i32> = HashMap::new();
        for t in &self.tris {
            let a = canon[t[0]];
            let b = canon[t[1]];
            let c = canon[t[2]];
            if a == b || b == c || c == a {
                return false; // degenerate triangle after dedup
            }
            for (u, v) in [(a, b), (b, c), (c, a)] {
                *dir.entry((u, v)).or_insert(0) += 1;
            }
        }
        for (&(u, v), &cnt) in &dir {
            if cnt != 1 {
                return false; // a directed edge used more than once
            }
            match dir.get(&(v, u)) {
                Some(&1) => {}
                _ => return false, // missing or duplicated opposite half-edge
            }
        }
        true
    }

    /// Euler characteristic `V - E + F` over snap-deduped vertices and unique
    /// undirected edges. For a closed manifold this equals `2 - 2*genus`, so a
    /// plain solid gives 2, one through-hole (genus 1) gives 0, three bores
    /// (genus 3) give -4.
    pub fn euler_characteristic(&self) -> i64 {
        use std::collections::HashSet;
        let canon = self.canonical_index_map();
        let mut vset: HashSet<usize> = HashSet::new();
        for &c in &canon {
            vset.insert(c);
        }
        let mut eset: HashSet<(usize, usize)> = HashSet::new();
        for t in &self.tris {
            let a = canon[t[0]];
            let b = canon[t[1]];
            let c = canon[t[2]];
            for (u, w) in [(a, b), (b, c), (c, a)] {
                let e = if u < w { (u, w) } else { (w, u) };
                eset.insert(e);
            }
        }
        let v = vset.len() as i64;
        let e = eset.len() as i64;
        let f = self.tris.len() as i64;
        v - e + f
    }

    /// Signed volume via the divergence theorem (`Σ a·(b×c)/6`). For a closed
    /// mesh with outward-facing (CCW-from-outside) triangles this is positive
    /// and equals the enclosed volume.
    pub fn signed_volume(&self) -> f64 {
        let mut v = 0.0;
        for t in &self.tris {
            let a = self.verts[t[0]];
            let b = self.verts[t[1]];
            let c = self.verts[t[2]];
            v += a.dot(b.cross(c));
        }
        v / 6.0
    }

    /// Total surface area — the sum of triangle areas.
    pub fn surface_area(&self) -> f64 {
        let mut s = 0.0;
        for t in &self.tris {
            let a = self.verts[t[0]];
            let b = self.verts[t[1]];
            let c = self.verts[t[2]];
            s += (b - a).cross(c - a).len() * 0.5;
        }
        s
    }

    /// Volume centroid (center of mass of the enclosed solid), via signed
    /// tetrahedra to the origin — the partner of [`Mesh::signed_volume`]. Falls
    /// back to the bounding-box center for a degenerate (zero-volume) mesh.
    pub fn centroid(&self) -> Vec3 {
        let mut vol = 0.0;
        let mut acc = Vec3::ZERO;
        for t in &self.tris {
            let a = self.verts[t[0]];
            let b = self.verts[t[1]];
            let c = self.verts[t[2]];
            let v = a.dot(b.cross(c)); // 6× the signed tet volume
            vol += v;
            acc = acc + (a + b + c) * v; // tet centroid = (a+b+c+0)/4; the /4 cancels
        }
        if vol.abs() < EPS {
            return self.bbox().center();
        }
        acc * (1.0 / (vol * 4.0))
    }
}

/// Extrude a 2D shape along +Z by `height`. The shape is normalized (solid
/// outers CCW, holes CW) and split into regions; each region's cap is
/// triangulated with hole bridging and both caps plus the side walls index
/// into ONE shared bottom+top vertex ring (the weld fix), so the result is a
/// watertight closed manifold and every bore becomes a true through-wall.
pub fn extrude(shape: &Shape, height: f64) -> Result<Mesh> {
    let mut s = shape.clone();
    s.normalize_windings();
    if s.is_empty() {
        return Err(CadError::Geometry("cannot extrude empty shape".into()));
    }

    let mut m = Mesh::new();
    let mut built = false;

    for region in s.regions() {
        if region.outer.points.len() < 3 {
            return Err(CadError::Geometry(
                "outer contour needs at least 3 points to extrude".into(),
            ));
        }
        let holes_slices: Vec<&[Vec2]> = region.holes.iter().map(|h| h.points.as_slice()).collect();
        // `ring` = outer verts followed by each hole's verts, in the CW order
        // normalize produced. `tris2d` are CCW index triples into `ring`.
        let (ring, tris2d) = triangulate_with_holes(&region.outer.points, &holes_slices)?;

        // ONE shared bottom ring and ONE shared top ring — both caps and walls
        // index into these (the weld fix). Bridges live only in `tris2d`
        // topology, never as extra vertices.
        let b0 = m.verts.len();
        for &p in &ring {
            m.verts.push(Vec3::new(p.x, p.y, 0.0));
        }
        let t0 = m.verts.len();
        for &p in &ring {
            m.verts.push(Vec3::new(p.x, p.y, height));
        }

        // Caps from the triangulation.
        for t in &tris2d {
            // bottom face points -Z: reverse winding
            m.tris.push([b0 + t[0], b0 + t[2], b0 + t[1]]);
            // top face points +Z
            m.tris.push([t0 + t[0], t0 + t[1], t0 + t[2]]);
        }

        // Side walls, one contiguous span per original loop boundary inside
        // `ring`: the outer loop first, then each hole. The single quad formula
        // yields OUTWARD walls for the CCW outer and INWARD walls for the CW
        // holes — no per-loop special-casing.
        let mut start = 0usize;
        push_wall(&mut m, b0, t0, start, region.outer.points.len());
        start += region.outer.points.len();
        for h in &region.holes {
            let len = h.points.len();
            push_wall(&mut m, b0, t0, start, len);
            start += len;
        }

        built = true;
    }

    if !built {
        return Err(CadError::Geometry("cannot extrude empty shape".into()));
    }
    ensure_closed_manifold(m, "extrude")
}

/// Post-condition guard for the solid generators (extrude/loft/sweep): the mesh
/// they build must be a closed 2-manifold. A non-manifold result is the signal
/// that the input profile was self-intersecting or degenerate (a bowtie, a
/// duplicated or spur vertex) and slipped past the per-field argument checks —
/// surface it as an error here rather than return an invalid "solid" that would
/// later corrupt a boolean, a volume/mass measurement, or an STL export.
fn ensure_closed_manifold(m: Mesh, op: &str) -> Result<Mesh> {
    // Directed-edge pairing alone can pass a pinched pseudo-manifold (e.g. a ring
    // revolved so a pole pinches the minor loop) whose Euler characteristic is
    // odd. Every closed orientable 2-manifold has χ = 2 − 2g, always even, so
    // reject an odd χ too — independently catching that garbage for every
    // generator (extrude/loft/sweep/revolve).
    if m.is_closed_manifold() && m.euler_characteristic() % 2 == 0 {
        Ok(m)
    } else {
        Err(CadError::Geometry(format!(
            "{op} produced a non-manifold solid — the profile is likely self-intersecting, open (for revolve, an open half-section must touch the axis; a closed ring must not), or has duplicate/degenerate vertices"
        )))
    }
}

/// Emit the side-wall quads for one loop occupying `[start, start+len)` inside
/// the shared bottom (`b0`) and top (`t0`) rings.
fn push_wall(m: &mut Mesh, b0: usize, t0: usize, start: usize, len: usize) {
    if len < 2 {
        return;
    }
    for i in 0..len {
        let ni = (i + 1) % len;
        let bi = b0 + start + i;
        let bni = b0 + start + ni;
        let ti = t0 + start + i;
        let tni = t0 + start + ni;
        m.tris.push([bi, bni, tni]);
        m.tris.push([bi, tni, ti]);
    }
}

/// Triangulate a CCW `outer` polygon with CW `holes` using Eberly's
/// keyhole hole-bridging. Returns `(ring, tris)` where `ring` is the flat
/// vertex list — `outer` verts followed by each hole's verts in order — and
/// `tris` are CCW index triples into `ring`. Bridges appear only as interior
/// diagonals shared by two triangles (they cancel), so the cap is watertight
/// and the ring layout matches the extrude wall spans exactly.
pub fn triangulate_with_holes(
    outer: &[Vec2],
    holes: &[&[Vec2]],
) -> Result<(Vec<Vec2>, Vec<[usize; 3]>)> {
    if outer.len() < 3 {
        return Err(CadError::Geometry(
            "outer contour needs at least 3 points to triangulate".into(),
        ));
    }

    // Shared ring: outer verts, then each hole's verts in the given order.
    let mut ring: Vec<Vec2> = Vec::with_capacity(outer.len());
    ring.extend_from_slice(outer);
    let mut hole_base: Vec<usize> = Vec::with_capacity(holes.len());
    for h in holes {
        hole_base.push(ring.len());
        ring.extend_from_slice(h);
    }

    // Working simple polygon as a list of ring indices; start with the outer
    // loop (CCW).
    let mut merged: Vec<usize> = (0..outer.len()).collect();

    // Merge holes right-to-left (descending rightmost x) so successive keyhole
    // bridges never overlap an already-inserted hole.
    let mut order: Vec<usize> = (0..holes.len()).collect();
    order.sort_by(|&i, &j| {
        let xi = rightmost_x(holes[i]);
        let xj = rightmost_x(holes[j]);
        xj.partial_cmp(&xi).unwrap_or(std::cmp::Ordering::Equal)
    });

    for &hi in &order {
        let hole = holes[hi];
        if hole.len() < 3 {
            continue; // degenerate hole: leave it to the wall pass only
        }
        let hk = hole.len();
        let hb = hole_base[hi];

        // Rightmost vertex M of the hole.
        let mut mi = 0usize;
        for i in 1..hk {
            if hole[i].x > hole[mi].x {
                mi = i;
            }
        }
        let m_pt = hole[mi];

        // Mutually visible position P in the current merged polygon.
        let pp = match find_bridge_vertex(&merged, &ring, m_pt) {
            Some(p) => p,
            None => continue, // no visible edge (degenerate); skip its cap hole
        };

        // Splice the hole into the merged polygon via the two-way bridge
        // P<->M: after P, walk the hole in its stored CW order from M back to M,
        // then duplicate P. The two coincident bridge edges form the seam.
        let mut hole_seq: Vec<usize> = Vec::with_capacity(hk + 1);
        for step in 0..=hk {
            hole_seq.push(hb + (mi + step) % hk);
        }
        let mut next: Vec<usize> = Vec::with_capacity(merged.len() + hole_seq.len() + 1);
        next.extend_from_slice(&merged[..=pp]);
        next.extend_from_slice(&hole_seq);
        next.push(merged[pp]);
        next.extend_from_slice(&merged[pp + 1..]);
        merged = next;
    }

    // Ear-clip the merged simple polygon (reusing the shared ear clipper /
    // fan fallback), then remap the local ears back to ring indices.
    let positions: Vec<Vec2> = merged.iter().map(|&ri| ring[ri]).collect();
    let local = triangulate(&positions)?;
    let tris: Vec<[usize; 3]> = local
        .iter()
        .map(|t| [merged[t[0]], merged[t[1]], merged[t[2]]])
        .collect();

    Ok((ring, tris))
}

/// Largest x coordinate among a point list (helper for hole ordering).
fn rightmost_x(pts: &[Vec2]) -> f64 {
    pts.iter().fold(f64::NEG_INFINITY, |acc, p| acc.max(p.x))
}

/// Eberly mutual-visibility search: from hole vertex `m`, cast a +X ray to the
/// nearest merged-polygon edge, take that edge's larger-x endpoint as the
/// candidate `P`, then, if a reflex vertex lies inside triangle `(M, hit, P)`,
/// choose the reflex vertex with the smallest angle to +X instead. Returns the
/// position of `P` within `merged`.
fn find_bridge_vertex(merged: &[usize], ring: &[Vec2], m: Vec2) -> Option<usize> {
    let n = merged.len();
    if n < 3 {
        return None;
    }

    // Nearest +X ray hit against merged edges crossing the line y = m.y.
    let mut best_x = f64::INFINITY;
    let mut hit_edge: Option<(usize, usize)> = None;
    let mut hit_pt = Vec2::ZERO;
    for i in 0..n {
        let ai = i;
        let bi = (i + 1) % n;
        let a = ring[merged[ai]];
        let b = ring[merged[bi]];
        // half-open straddle test avoids double-counting shared vertices
        let straddle = (a.y <= m.y && b.y > m.y) || (b.y <= m.y && a.y > m.y);
        if !straddle {
            continue;
        }
        let dy = b.y - a.y;
        if dy.abs() < EPS {
            continue;
        }
        let t = (m.y - a.y) / dy;
        let x = a.x + t * (b.x - a.x);
        if x >= m.x - EPS && x < best_x {
            best_x = x;
            hit_edge = Some((ai, bi));
            hit_pt = Vec2::new(x, m.y);
        }
    }

    let (ai, bi) = hit_edge?;
    let a = ring[merged[ai]];
    let b = ring[merged[bi]];
    // Candidate P: the intersected edge's endpoint with the larger x.
    let p_pos = if a.x >= b.x { ai } else { bi };
    let p_pt = ring[merged[p_pos]];

    // If the ray hit a vertex directly, it is trivially visible.
    if (p_pt - hit_pt).len() < EPS {
        return Some(p_pos);
    }

    // Otherwise consult reflex vertices inside triangle (M, hit, P).
    let tri = [m, hit_pt, p_pt];
    let mut chosen = p_pos;
    let mut best_angle = (p_pt - m).y.atan2((p_pt - m).x).abs();
    let mut best_dist = (p_pt - m).len_sq();
    for i in 0..n {
        if i == p_pos {
            continue;
        }
        let vprev = ring[merged[(i + n - 1) % n]];
        let v = ring[merged[i]];
        let vnext = ring[merged[(i + 1) % n]];
        // reflex for a CCW polygon: interior turn is clockwise
        let reflex = (v - vprev).cross(vnext - v) < 0.0;
        if !reflex {
            continue;
        }
        if !point_in_tri(v, tri[0], tri[1], tri[2]) {
            continue;
        }
        let d = v - m;
        let ang = d.y.atan2(d.x).abs();
        let dist = d.len_sq();
        if ang < best_angle - EPS || (ang < best_angle + EPS && dist < best_dist) {
            best_angle = ang;
            best_dist = dist;
            chosen = i;
        }
    }
    Some(chosen)
}

/// Ear-clipping triangulation of a simple polygon (CCW). Returns index triples
/// into `pts`. Robust enough for convex and mildly concave shapes.
pub fn triangulate(pts: &[Vec2]) -> Result<Vec<[usize; 3]>> {
    let n = pts.len();
    if n < 3 {
        return Err(CadError::Geometry("need >= 3 points to triangulate".into()));
    }
    let mut idx: Vec<usize> = (0..n).collect();
    let mut out = Vec::with_capacity(n - 2);
    let mut guard = 0;
    let max_guard = n * n + 16;

    while idx.len() > 3 {
        let m = idx.len();
        let mut clipped = false;
        for i in 0..m {
            let i0 = idx[(i + m - 1) % m];
            let i1 = idx[i];
            let i2 = idx[(i + 1) % m];
            let a = pts[i0];
            let b = pts[i1];
            let c = pts[i2];
            // convex vertex? (CCW polygon => cross > 0)
            if (b - a).cross(c - b) <= EPS {
                continue;
            }
            // no other vertex STRICTLY inside triangle a,b,c. Vertices that
            // coincide with an ear corner are skipped: keyhole hole-bridging
            // (see `triangulate_with_holes`) splices duplicate bridge endpoints
            // into the polygon, and a strict/coincidence-aware test is what lets
            // the ear clipper triangulate that zero-width slit instead of
            // stalling into the fan fallback.
            let mut ear = true;
            for &k in &idx {
                if k == i0 || k == i1 || k == i2 {
                    continue;
                }
                let p = pts[k];
                if (p - a).len_sq() < EPS || (p - b).len_sq() < EPS || (p - c).len_sq() < EPS {
                    continue; // coincident with a corner (bridge duplicate)
                }
                if point_in_tri_strict(p, a, b, c) {
                    ear = false;
                    break;
                }
            }
            if ear {
                out.push([i0, i1, i2]);
                idx.remove(i);
                clipped = true;
                break;
            }
        }
        guard += 1;
        if !clipped || guard > max_guard {
            // Stall: no strictly-convex ear remains. A simple polygon always has
            // at least three convex corners, so a full pass finding none means
            // the remaining loop is a near-collinear sliver whose corners all sit
            // below the convexity epsilon (common when a dense, smooth profile —
            // an involute gear flank, a fine arc — is clipped down to its last
            // few points). Keep every ear already clipped and fan *the remaining
            // loop in order*: its triangles are thin but share exactly the
            // boundary edges the side walls use, so an extruded solid stays a
            // closed manifold — unlike the old fan over the whole original
            // polygon, which discarded the good clips and tore the cap open on
            // any concave shape. Always terminates; never panics.
            let base = idx[0];
            for w in 1..idx.len() - 1 {
                out.push([base, idx[w], idx[w + 1]]);
            }
            return Ok(out);
        }
    }
    out.push([idx[0], idx[1], idx[2]]);
    Ok(out)
}

fn point_in_tri(p: Vec2, a: Vec2, b: Vec2, c: Vec2) -> bool {
    let d1 = (p - a).cross(b - a);
    let d2 = (p - b).cross(c - b);
    let d3 = (p - c).cross(a - c);
    let has_neg = d1 < 0.0 || d2 < 0.0 || d3 < 0.0;
    let has_pos = d1 > 0.0 || d2 > 0.0 || d3 > 0.0;
    !(has_neg && has_pos)
}

/// Strictly-inside test (all three edge signs agree by more than `EPS`); points
/// on or near an edge are NOT inside. Used by the ear clipper so a vertex lying
/// on a candidate ear's boundary — common along keyhole bridge seams — does not
/// spuriously veto the ear.
fn point_in_tri_strict(p: Vec2, a: Vec2, b: Vec2, c: Vec2) -> bool {
    let d1 = (p - a).cross(b - a);
    let d2 = (p - b).cross(c - b);
    let d3 = (p - c).cross(a - c);
    (d1 < -EPS && d2 < -EPS && d3 < -EPS) || (d1 > EPS && d2 > EPS && d3 > EPS)
}

/// Revolve a profile (list of XY points, X = radius ≥ 0, Y = height) around the
/// Z axis to produce a solid of revolution. The profile's row edges are skinned
/// through `seg` angular sectors with the seam welded (modular wrap), so the
/// side surface is closed all the way round.
///
/// Two profile shapes produce a watertight solid:
///
/// * **Lathe / cone** — an **open** half-section that touches the axis (X = 0).
///   An on-axis point is a **pole**: all its angular copies are one shared
///   vertex, and the sector quad touching it collapses to a single fan triangle.
///   A profile running `0 0 … 0 h` therefore closes as bottom-pole fan, side
///   skin, top-pole fan. (A *closed* contour touching the axis — e.g. the
///   lathe-knob half-section marked `closed` — behaves identically: it is not
///   wrapped, because its on-axis rows already cap it.)
///
/// * **Torus** — a **closed cross-section that does not touch the axis**. There
///   is no pole to cap the rims, so the *minor loop* must close: the edge from
///   the last row back to the first is skinned, yielding a genus-1 closed
///   2-manifold. Closure must be signalled **explicitly** by repeating the first
///   point at the end of `profile` (that duplicate is dropped so the wrap edge is
///   not degenerate). Position alone cannot distinguish a closed ring from an
///   open chain, so an *open* off-axis polyline is **not** auto-closed.
///
/// Any other profile — a single off-axis segment, an open off-axis chain, or a
/// closed ring that pinches the axis at an interior point — is not a solid of
/// revolution: it leaves an open rim (or an odd-genus pinch) and is rejected by
/// the closed-manifold guard rather than returned as an invalid "solid".
pub fn revolve(profile: &[Vec2], seg: usize) -> Result<Mesh> {
    if profile.len() < 2 {
        return Err(CadError::Geometry(
            "revolve profile needs >= 2 points".into(),
        ));
    }
    if profile.iter().any(|p| p.x < -EPS) {
        return Err(CadError::Geometry(
            "revolve profile radius (x) must be >= 0".into(),
        ));
    }
    let seg = seg.max(3);

    // Explicit closure signal: a repeated first point marks a closed cross-
    // section. Drop the duplicate so the wrap edge isn't degenerate; the
    // remaining rows are the loop.
    let dup_close = profile.len() >= 3 && (profile[0] - profile[profile.len() - 1]).len() <= EPS;
    let rows = if dup_close {
        profile.len() - 1
    } else {
        profile.len()
    };
    if rows < 2 {
        return Err(CadError::Geometry(
            "revolve profile needs >= 2 distinct points".into(),
        ));
    }

    // Wrap the minor loop into a torus ONLY when the profile is explicitly closed
    // AND no row touches the axis. A closed profile that touches the axis is a
    // lathe (its on-axis rows are poles that cap it); an open profile is never
    // auto-closed (so an open off-axis chain stays open and is rejected below).
    let on_axis: Vec<bool> = (0..rows).map(|j| profile[j].x.abs() <= EPS).collect();
    let closed_loop = dup_close && !on_axis.iter().any(|&a| a);
    let mut m = Mesh::new();

    // One shared pole vertex per on-axis (x≈0) profile row; every sector reuses
    // it so the axis is a single welded seam, not `seg` coincident vertices.
    let mut pole = vec![0usize; rows];
    for j in 0..rows {
        if on_axis[j] {
            pole[j] = m.verts.len();
            m.verts.push(Vec3::new(0.0, 0.0, profile[j].y));
        }
    }

    // vid[i][j] = vertex index for sector i, row j (the shared pole if on-axis).
    let mut vid = vec![vec![0usize; rows]; seg];
    for (i, row) in vid.iter_mut().enumerate() {
        let a = TAU * (i as f64 / seg as f64);
        let (s, c) = a.sin_cos();
        for (j, slot) in row.iter_mut().enumerate() {
            if on_axis[j] {
                *slot = pole[j];
            } else {
                *slot = m.verts.len();
                m.verts
                    .push(Vec3::new(profile[j].x * c, profile[j].x * s, profile[j].y));
            }
        }
    }

    // Skin each profile edge across every sector; a quad corner that lands on a
    // pole collapses the quad to one triangle (drop the degenerate half). When
    // the profile is a closed loop, the final edge wraps row (rows-1) → row 0,
    // closing the minor loop into a torus.
    let minor_edges = if closed_loop { rows } else { rows - 1 };
    for i in 0..seg {
        let ni = (i + 1) % seg;
        for j in 0..minor_edges {
            let j1 = (j + 1) % rows;
            let a = vid[i][j];
            let b = vid[ni][j];
            let c = vid[ni][j1];
            let d = vid[i][j1];
            if a != b {
                m.tris.push([a, b, c]);
            }
            if c != d {
                m.tris.push([a, c, d]);
            }
        }
    }

    // A torus cross-section may be wound either way; normalize to outward normals
    // (positive enclosed volume) so a clockwise ring isn't returned inside-out.
    // The lathe path is left untouched — a valid lathe already has positive
    // volume, so this never flips it.
    if closed_loop && m.signed_volume() < 0.0 {
        for tri in &mut m.tris {
            tri.swap(1, 2);
        }
    }

    ensure_closed_manifold(m, "revolve")
}

/// Loft (skin) a watertight solid through a stack of 2D `profiles`, each placed
/// at the matching height in `zs` (ascending). Adjacent profiles are joined by a
/// triangle skin and the first and last are capped, so the surface closes into a
/// 2-manifold — think nozzles, ducts, tapered housings, blended adapters.
///
/// Every profile is resampled to a common vertex count (`seg`, else the largest
/// input count, min 3) by arc length, forced counter-clockwise, and rotation-
/// aligned to the previous ring to minimize twist. v1 uses each profile's outer
/// loop only — interior holes are ignored.
pub fn loft(profiles: &[&[Vec2]], zs: &[f64], seg: usize) -> Result<Mesh> {
    if profiles.len() < 2 {
        return Err(CadError::Geometry("loft needs at least 2 profiles".into()));
    }
    if zs.len() != profiles.len() {
        return Err(CadError::Geometry(
            "loft: zs length must match the profile count".into(),
        ));
    }
    for p in profiles {
        if p.len() < 3 {
            return Err(CadError::Geometry(
                "loft profile needs at least 3 points".into(),
            ));
        }
    }

    // Common vertex count across every ring.
    let n = seg
        .max(profiles.iter().map(|p| p.len()).max().unwrap_or(3))
        .max(3);

    // Resample → CCW → align each ring to the previous one.
    let mut rings: Vec<Vec<Vec2>> = Vec::with_capacity(profiles.len());
    for (k, p) in profiles.iter().enumerate() {
        let mut ring = resample_closed(p, n);
        if signed_area_pts(&ring) < 0.0 {
            ring.reverse();
        }
        if k > 0 {
            let prev = rings[k - 1].clone();
            align_ring(&mut ring, &prev);
        }
        rings.push(ring);
    }

    // One shared vertex ring per profile, at its z.
    let mut m = Mesh::new();
    let mut base: Vec<usize> = Vec::with_capacity(rings.len());
    for (ring, &z) in rings.iter().zip(zs) {
        base.push(m.verts.len());
        for &pt in ring {
            m.verts.push(Vec3::new(pt.x, pt.y, z));
        }
    }

    // Skin walls between adjacent rings (CCW rings → outward normals, matching
    // the extrude wall formula).
    for k in 0..rings.len() - 1 {
        let (b, t) = (base[k], base[k + 1]);
        for i in 0..n {
            let ni = (i + 1) % n;
            m.tris.push([b + i, b + ni, t + ni]);
            m.tris.push([b + i, t + ni, t + i]);
        }
    }

    // Caps: first ring faces -Z (reversed winding), last ring faces +Z. Reuse
    // the extrude cap routine; with no holes the returned ring equals the input,
    // so cap verts coincide with the skin's ring verts (watertight).
    let (_r0, tris0) = triangulate_with_holes(&rings[0], &[])?;
    let b0 = base[0];
    for tr in &tris0 {
        m.tris.push([b0 + tr[0], b0 + tr[2], b0 + tr[1]]);
    }
    let last = rings.len() - 1;
    let (_rl, trisl) = triangulate_with_holes(&rings[last], &[])?;
    let bl = base[last];
    for tr in &trisl {
        m.tris.push([bl + tr[0], bl + tr[1], bl + tr[2]]);
    }

    ensure_closed_manifold(m, "loft")
}

/// Sweep a 2D cross-section `profile` along a 2D `path` (a polyline in the XY
/// plane) into a solid that follows the path — pipes, tubes, handles, moldings.
/// At each path vertex (a *station*) the profile is stood up perpendicular to the
/// path: its local `(u, v)` map to the in-plane normal (⊥ the path tangent, in
/// XY) and `+Z`. Adjacent stations are skinned and the two ends capped.
///
/// The profile may carry **holes** (a bore) — it sweeps as a hollow tube/pipe,
/// reusing the extruder's keyhole-bridged caps and per-loop walls.
///
/// v1 scope (documented, like `loft`): the path is a 2D XY polyline; the first
/// region of the profile (outer + its holes) is used; the path is **open** (two
/// caps). Faceted — the path polyline is the tessellation; very tight bends where
/// the miter self-intersects may show artifacts.
pub fn sweep(profile: &Shape, path: &[Vec3]) -> Result<Mesh> {
    if path.len() < 2 {
        return Err(CadError::Geometry(
            "sweep path needs at least 2 points".into(),
        ));
    }
    // Normalize so the outer contour is CCW and any holes CW (extrude's invariant).
    let mut prof = profile.clone();
    prof.normalize_windings();
    let regions = prof.regions();
    let region = regions
        .first()
        .ok_or_else(|| CadError::Geometry("sweep profile is empty".into()))?;
    if region.outer.points.len() < 3 {
        return Err(CadError::Geometry(
            "sweep profile needs at least 3 points".into(),
        ));
    }
    // Flat ring (outer then each hole) + cap triangulation — the extrude layout.
    let holes_slices: Vec<&[Vec2]> = region.holes.iter().map(|h| h.points.as_slice()).collect();
    let (ring, tris2d) = triangulate_with_holes(&region.outer.points, &holes_slices)?;

    let dir = |a: Vec3, b: Vec3| -> Vec3 {
        let d = b - a;
        if d.len() < EPS {
            Vec3::ZERO
        } else {
            d.normalized()
        }
    };

    // Per-station unit tangent: averaged at interior vertices, single-segment at
    // the open ends.
    let stations = path.len();
    let tangents: Vec<Vec3> = (0..stations)
        .map(|i| {
            if i == 0 {
                dir(path[0], path[1])
            } else if i == stations - 1 {
                dir(path[stations - 2], path[stations - 1])
            } else {
                let s = dir(path[i - 1], path[i]) + dir(path[i], path[i + 1]);
                if s.len() < EPS {
                    dir(path[i], path[i + 1])
                } else {
                    s.normalized()
                }
            }
        })
        .collect();

    // Rotation-minimizing (parallel-transport) frame. Seed N0 ⊥ T0, then carry N
    // forward by the minimal rotation T_{i-1}→T_i; the bitangent is T_i × N each
    // station (right-handed N×B=T, matching the extrude/loft skin). A planar z=0
    // path keeps N in XY and B ≈ ±Z — i.e. the original 2D behavior.
    let t0 = tangents[0];
    let seed = if t0.x.abs() <= t0.y.abs() && t0.x.abs() <= t0.z.abs() {
        Vec3::new(1.0, 0.0, 0.0)
    } else if t0.y.abs() <= t0.z.abs() {
        Vec3::new(0.0, 1.0, 0.0)
    } else {
        Vec3::new(0.0, 0.0, 1.0)
    };
    let mut n = t0.cross(seed).normalized();

    let mut base: Vec<usize> = Vec::with_capacity(stations);
    let mut m = Mesh::new();
    for i in 0..stations {
        if i > 0 {
            let axis = tangents[i - 1].cross(tangents[i]);
            if axis.len() > EPS {
                let angle = tangents[i - 1].dot(tangents[i]).clamp(-1.0, 1.0).acos();
                n = rotate_about(n, axis.normalized(), angle);
            }
        }
        let b = tangents[i].cross(n).normalized();
        let origin = path[i];
        base.push(m.verts.len());
        for &p in &ring {
            m.verts.push(origin + n * p.x + b * p.y);
        }
    }

    // Walls: skin each loop span (outer, then each hole) between adjacent
    // stations. push_wall wraps within [start, start+len), so the CCW outer and
    // CW holes get outward / inward walls automatically — a hollow tube.
    for k in 0..stations - 1 {
        let (b, t) = (base[k], base[k + 1]);
        let mut start = 0usize;
        push_wall(&mut m, b, t, start, region.outer.points.len());
        start += region.outer.points.len();
        for h in &region.holes {
            let len = h.points.len();
            push_wall(&mut m, b, t, start, len);
            start += len;
        }
    }

    // Annular end caps from the profile triangulation (start reversed).
    let b0 = base[0];
    let bl = *base.last().unwrap();
    for tr in &tris2d {
        m.tris.push([b0 + tr[0], b0 + tr[2], b0 + tr[1]]);
        m.tris.push([bl + tr[0], bl + tr[1], bl + tr[2]]);
    }

    // Normalize to outward orientation (N may point either way along the path).
    if m.signed_volume() < 0.0 {
        for tri in &mut m.tris {
            tri.swap(1, 2);
        }
    }
    ensure_closed_manifold(m, "sweep")
}

/// Rodrigues rotation of `v` about a **unit** axis `k` by `angle` radians.
/// Shared by `sweep`'s parallel-transport frame and `bevel`'s fillet planes.
pub(crate) fn rotate_about(v: Vec3, k: Vec3, angle: f64) -> Vec3 {
    let (s, c) = angle.sin_cos();
    v * c + k.cross(v) * s + k * (k.dot(v) * (1.0 - c))
}

/// Quantize a point to an integer grid cell of side `1/inv` — the shared kernel
/// of every coincident-vertex weld in the 3D kernel (`canonical_index_map`,
/// [`weld`], and the CSG output stitcher). Callers pick `inv` from the model
/// extent and, where a stable origin matters, pass `v` already offset.
pub(crate) fn snap_key(v: Vec3, inv: f64) -> (i64, i64, i64) {
    (
        (v.x * inv).round() as i64,
        (v.y * inv).round() as i64,
        (v.z * inv).round() as i64,
    )
}

/// Weld points within `grid` to unique representatives; returns the deduped
/// points and a map from each input index to its representative. Shared by the
/// bevel polytope builder and any generator needing a grid-snapped vertex set.
pub(crate) fn weld(pts: &[Vec3], grid: f64) -> (Vec<Vec3>, Vec<usize>) {
    use std::collections::HashMap;
    let inv = 1.0 / grid;
    let mut map: HashMap<(i64, i64, i64), usize> = HashMap::new();
    let mut out: Vec<Vec3> = Vec::new();
    let mut idx = vec![0usize; pts.len()];
    for (i, &p) in pts.iter().enumerate() {
        let rep = *map.entry(snap_key(p, inv)).or_insert_with(|| {
            out.push(p);
            out.len() - 1
        });
        idx[i] = rep;
    }
    (out, idx)
}

/// Distinct outward face planes of a mesh as `(unit normal, offset)` where a
/// point `x` on the plane satisfies `normal · x = offset`. Deduped by a
/// quantized key so coplanar triangles collapse to one plane. Shared by the CSG
/// half-space clipper and the bevel convex-polytope builder (which wraps the
/// tuples in its own oriented-plane type).
pub(crate) fn face_planes(mesh: &Mesh) -> Vec<(Vec3, f64)> {
    use std::collections::HashMap;
    let mut seen: HashMap<(i64, i64, i64, i64), ()> = HashMap::new();
    let mut out = Vec::new();
    let q = |x: f64| (x * 1e4).round() as i64;
    for t in &mesh.tris {
        let (a, b, c) = (mesh.verts[t[0]], mesh.verts[t[1]], mesh.verts[t[2]]);
        let nn = (b - a).cross(c - a);
        if nn.len() < EPS {
            continue;
        }
        let n = nn.normalized();
        let w = n.dot(a);
        if seen.insert((q(n.x), q(n.y), q(n.z), q(w)), ()).is_none() {
            out.push((n, w));
        }
    }
    out
}

/// A helical path (for [`sweep`]): a point every `seg` steps per turn, rising
/// `pitch` per turn, for `turns` turns. `(r·cosθ, r·sinθ, pitch·θ/2π)`.
pub fn helix(radius: f64, pitch: f64, turns: f64, seg: usize) -> Result<Vec<Vec3>> {
    if radius <= EPS {
        return Err(CadError::Geometry("helix radius must be positive".into()));
    }
    if turns <= EPS {
        return Err(CadError::Geometry("helix turns must be positive".into()));
    }
    let seg = seg.max(3);
    let steps = ((turns * seg as f64).ceil() as usize).max(2);
    let mut pts = Vec::with_capacity(steps + 1);
    for i in 0..=steps {
        let theta = turns * TAU * (i as f64) / (steps as f64);
        pts.push(Vec3::new(
            radius * theta.cos(),
            radius * theta.sin(),
            pitch * theta / TAU,
        ));
    }
    Ok(pts)
}

/// Signed area of a closed polygon (counter-clockwise positive), shoelace.
fn signed_area_pts(p: &[Vec2]) -> f64 {
    let n = p.len();
    if n < 3 {
        return 0.0;
    }
    let mut a = 0.0;
    for i in 0..n {
        a += p[i].cross(p[(i + 1) % n]);
    }
    a * 0.5
}

/// Resample a closed polygon to exactly `n` points equally spaced by arc length.
fn resample_closed(points: &[Vec2], n: usize) -> Vec<Vec2> {
    let n = n.max(3);
    let m = points.len();
    let mut seg_len = Vec::with_capacity(m);
    let mut total = 0.0;
    for i in 0..m {
        let l = (points[(i + 1) % m] - points[i]).len();
        seg_len.push(l);
        total += l;
    }
    if total <= EPS {
        return vec![points[0]; n];
    }
    let step = total / n as f64;
    let mut out = Vec::with_capacity(n);
    let mut i = 0usize; // current edge
    let mut acc = 0.0; // arc length at the start of edge i
    for k in 0..n {
        let target = k as f64 * step;
        while i < m && acc + seg_len[i] < target {
            acc += seg_len[i];
            i += 1;
        }
        if i >= m {
            out.push(points[0]);
            continue;
        }
        let t = if seg_len[i] > EPS {
            (target - acc) / seg_len[i]
        } else {
            0.0
        };
        out.push(points[i].lerp(points[(i + 1) % m], t));
    }
    out
}

/// Rotate `ring`'s start index to best match `prev` (minimize summed squared
/// distance), reducing twist between adjacent loft sections. Both are length `n`.
fn align_ring(ring: &mut [Vec2], prev: &[Vec2]) {
    let n = ring.len();
    if n == 0 || prev.len() != n {
        return;
    }
    let mut best_off = 0usize;
    let mut best = f64::INFINITY;
    for off in 0..n {
        let mut sum = 0.0;
        for i in 0..n {
            sum += (ring[(i + off) % n] - prev[i]).len_sq();
            if sum >= best {
                break;
            }
        }
        if sum < best {
            best = sum;
            best_off = off;
        }
    }
    if best_off != 0 {
        ring.rotate_left(best_off);
    }
}
