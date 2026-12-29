//! Procedural mesh generation for the fret-hand scene.
//!
//! Produces simple indexed triangle meshes (position + normal) with a solid
//! RGBA color per part. No textures, no external assets. The geometry matches
//! the coordinate system used by the original Three.js page.

use crate::math::Vec3;
use crate::skeleton::*;
use crate::ik::pose_hand;
use crate::chords::Chord;

#[derive(Clone, Debug)]
pub struct Mesh {
    pub name: String,
    pub positions: Vec<f32>, // xyz
    pub normals: Vec<f32>,   // xyz
    pub indices: Vec<u32>,
    pub color: [f32; 4], // rgba 0..1
}

impl Mesh {
    pub fn new(name: impl Into<String>, color: [f32; 4]) -> Self {
        Self { name: name.into(), positions: Vec::new(), normals: Vec::new(), indices: Vec::new(), color }
    }

    fn push_vertex(&mut self, p: Vec3, n: Vec3) -> u32 {
        let idx = (self.positions.len() / 3) as u32;
        self.positions.extend_from_slice(&[p.x, p.y, p.z]);
        self.normals.extend_from_slice(&[n.x, n.y, n.z]);
        idx
    }

    fn push_tri(&mut self, a: u32, b: u32, c: u32) {
        self.indices.extend_from_slice(&[a, b, c]);
    }

    fn push_quad(&mut self, p0: Vec3, p1: Vec3, p2: Vec3, p3: Vec3) {
        let n = p1.sub(p0).cross(p2.sub(p0)).normalize();
        let a = self.push_vertex(p0, n);
        let b = self.push_vertex(p1, n);
        let c = self.push_vertex(p2, n);
        let d = self.push_vertex(p3, n);
        self.push_tri(a, b, c);
        self.push_tri(a, c, d);
    }

    pub fn extend(&mut self, other: &Mesh) {
        let base = (self.positions.len() / 3) as u32;
        self.positions.extend_from_slice(&other.positions);
        self.normals.extend_from_slice(&other.normals);
        self.indices.extend(other.indices.iter().map(|i| i + base));
    }
}

#[derive(Clone, Debug)]
pub struct Scene {
    pub meshes: Vec<Mesh>,
}

impl Scene {
    pub fn new() -> Self { Self { meshes: Vec::new() } }
    pub fn push(&mut self, mesh: Mesh) { if !mesh.indices.is_empty() { self.meshes.push(mesh); } }
}

impl Default for Scene {
    fn default() -> Self { Self::new() }
}

fn add_box(mesh: &mut Mesh, center: Vec3, size: Vec3) {
    let hx = size.x * 0.5;
    let hy = size.y * 0.5;
    let hz = size.z * 0.5;
    let (x, y, z) = (center.x, center.y, center.z);
    // +Y top
    mesh.push_quad(Vec3::new(x-hx,y+hy,z-hz), Vec3::new(x-hx,y+hy,z+hz), Vec3::new(x+hx,y+hy,z+hz), Vec3::new(x+hx,y+hy,z-hz));
    // -Y bottom
    mesh.push_quad(Vec3::new(x-hx,y-hy,z+hz), Vec3::new(x-hx,y-hy,z-hz), Vec3::new(x+hx,y-hy,z-hz), Vec3::new(x+hx,y-hy,z+hz));
    // +Z front
    mesh.push_quad(Vec3::new(x-hx,y-hy,z+hz), Vec3::new(x+hx,y-hy,z+hz), Vec3::new(x+hx,y+hy,z+hz), Vec3::new(x-hx,y+hy,z+hz));
    // -Z back
    mesh.push_quad(Vec3::new(x+hx,y-hy,z-hz), Vec3::new(x-hx,y-hy,z-hz), Vec3::new(x-hx,y+hy,z-hz), Vec3::new(x+hx,y+hy,z-hz));
    // +X right
    mesh.push_quad(Vec3::new(x+hx,y-hy,z+hz), Vec3::new(x+hx,y-hy,z-hz), Vec3::new(x+hx,y+hy,z-hz), Vec3::new(x+hx,y+hy,z+hz));
    // -X left
    mesh.push_quad(Vec3::new(x-hx,y-hy,z-hz), Vec3::new(x-hx,y-hy,z+hz), Vec3::new(x-hx,y+hy,z+hz), Vec3::new(x-hx,y+hy,z-hz));
}

fn add_sphere(mesh: &mut Mesh, center: Vec3, radius: f32, seg: u32, ring: u32) {
    add_ellipsoid(mesh, center, Vec3::new(radius, radius, radius), seg, ring);
}

fn add_ellipsoid(mesh: &mut Mesh, center: Vec3, radii: Vec3, seg: u32, ring: u32) {
    for i in 0..ring {
        let t0 = std::f32::consts::PI * (i as f32) / (ring as f32);
        let t1 = std::f32::consts::PI * ((i + 1) as f32) / (ring as f32);
        for j in 0..seg {
            let p0 = 2.0 * std::f32::consts::PI * (j as f32) / (seg as f32);
            let p1 = 2.0 * std::f32::consts::PI * ((j + 1) as f32) / (seg as f32);
            let v = |t: f32, p: f32| -> (Vec3, Vec3) {
                let u = Vec3::new(t.sin() * p.cos(), t.cos(), t.sin() * p.sin());
                // surface normal of an ellipsoid is (x/rx^2, y/ry^2, z/rz^2)
                let n = Vec3::new(
                    u.x / radii.x.max(1e-4),
                    u.y / radii.y.max(1e-4),
                    u.z / radii.z.max(1e-4),
                ).normalize();
                let pos = center.add(Vec3::new(u.x * radii.x, u.y * radii.y, u.z * radii.z));
                (pos, n)
            };
            let (a, na) = v(t0, p0);
            let (b, nb) = v(t1, p0);
            let (c, nc) = v(t1, p1);
            let (d, nd) = v(t0, p1);
            let ia = mesh.push_vertex(a, na);
            let ib = mesh.push_vertex(b, nb);
            let ic = mesh.push_vertex(c, nc);
            let id = mesh.push_vertex(d, nd);
            if i != 0 { mesh.push_tri(ia, ib, ic); }
            if i + 1 != ring { mesh.push_tri(ia, ic, id); }
        }
    }
}

/// Extrude a 2D XY cross-section along Z from z0 to z1 (capped at both ends).
fn add_extrusion(mesh: &mut Mesh, outline: &[(f32, f32)], z0: f32, z1: f32) {
    let n = outline.len();
    for i in 0..n {
        let (x0, y0) = outline[i];
        let (x1, y1) = outline[(i + 1) % n];
        let normal = Vec3::new(y1 - y0, -(x1 - x0), 0.0).normalize();
        let a = mesh.push_vertex(Vec3::new(x0, y0, z0), normal);
        let b = mesh.push_vertex(Vec3::new(x1, y1, z0), normal);
        let c = mesh.push_vertex(Vec3::new(x1, y1, z1), normal);
        let d = mesh.push_vertex(Vec3::new(x0, y0, z0 + (z1 - z0)), normal);
        mesh.push_tri(a, b, c);
        mesh.push_tri(a, c, d);
    }
    // caps via triangle fan to centroid
    let mut cx = 0.0; let mut cy = 0.0;
    for &(x, y) in outline { cx += x; cy += y; }
    cx /= n as f32; cy /= n as f32;
    let front_n = Vec3::new(0.0, 0.0, 1.0);
    let back_n = Vec3::new(0.0, 0.0, -1.0);
    for i in 0..n {
        let (x0, y0) = outline[i];
        let (x1, y1) = outline[(i + 1) % n];
        let f0 = mesh.push_vertex(Vec3::new(x0, y0, z1), front_n);
        let f1 = mesh.push_vertex(Vec3::new(x1, y1, z1), front_n);
        let fc = mesh.push_vertex(Vec3::new(cx, cy, z1), front_n);
        mesh.push_tri(fc, f0, f1);
        let b0 = mesh.push_vertex(Vec3::new(x0, y0, z0), back_n);
        let b1 = mesh.push_vertex(Vec3::new(x1, y1, z0), back_n);
        let bc = mesh.push_vertex(Vec3::new(cx, cy, z0), back_n);
        mesh.push_tri(bc, b1, b0);
    }
}

fn add_cylinder(mesh: &mut Mesh, p0: Vec3, p1: Vec3, radius0: f32, radius1: f32, seg: u32, cap: bool) {
    let axis = p1.sub(p0);
    let len = axis.length();
    if len < 1e-6 { return; }
    let y = axis.scale(1.0 / len);
    // build an orthonormal basis
    let helper = if y.x.abs() < 0.8 { Vec3::new(1.0, 0.0, 0.0) } else { Vec3::new(0.0, 0.0, 1.0) };
    let x = y.cross(helper).normalize();
    let z = x.cross(y);
    for i in 0..seg {
        let a0 = 2.0 * std::f32::consts::PI * (i as f32) / (seg as f32);
        let a1 = 2.0 * std::f32::consts::PI * ((i + 1) as f32) / (seg as f32);
        let c0 = a0.cos(); let s0 = a0.sin();
        let c1 = a1.cos(); let s1 = a1.sin();
        let n0 = x.scale(c0).add(z.scale(s0)).normalize();
        let n1 = x.scale(c1).add(z.scale(s1)).normalize();
        let q0 = p0.add(x.scale(c0 * radius0)).add(z.scale(s0 * radius0));
        let q1 = p0.add(x.scale(c1 * radius0)).add(z.scale(s1 * radius0));
        let q2 = p1.add(x.scale(c1 * radius1)).add(z.scale(s1 * radius1));
        let q3 = p1.add(x.scale(c0 * radius1)).add(z.scale(s0 * radius1));
        let i0 = mesh.push_vertex(q0, n0);
        let i1 = mesh.push_vertex(q1, n1);
        let i2 = mesh.push_vertex(q2, n1);
        let i3 = mesh.push_vertex(q3, n0);
        mesh.push_tri(i0, i1, i2);
        mesh.push_tri(i0, i2, i3);
        if cap {
            // bottom cap
            let bc = mesh.push_vertex(p0, y.scale(-1.0));
            let b0 = mesh.push_vertex(q0, y.scale(-1.0));
            let b1 = mesh.push_vertex(q1, y.scale(-1.0));
            mesh.push_tri(bc, b1, b0);
            // top cap
            let tc = mesh.push_vertex(p1, y);
            let t0 = mesh.push_vertex(q3, y);
            let t1 = mesh.push_vertex(q2, y);
            mesh.push_tri(tc, t1, t0);
        }
    }
}

const COLOR_NECK: [f32; 4] = [0.227, 0.149, 0.094, 1.0]; // #3a2618
const COLOR_BOARD: [f32; 4] = [0.122, 0.090, 0.078, 1.0]; // #1f1714
const COLOR_NUT: [f32; 4] = [0.941, 0.902, 0.824, 1.0]; // #f0e6d2
const COLOR_FRET: [f32; 4] = [0.784, 0.800, 0.824, 1.0]; // #c8ccd2
const COLOR_STRING: [f32; 4] = [0.78, 0.78, 0.80, 1.0];
const COLOR_SKIN: [f32; 4] = [0.949, 0.757, 0.306, 1.0]; // #f2c14e
const COLOR_SKIN_DARK: [f32; 4] = [0.863, 0.643, 0.227, 1.0]; // #dca43a
const COLOR_NAIL: [f32; 4] = [1.0, 0.91, 0.72, 1.0];
const COLOR_MARK: [f32; 4] = [0.18, 0.659, 0.416, 1.0]; // #2ea86a
const COLOR_MARK_RING: [f32; 4] = [0.918, 1.0, 0.953, 1.0];

pub fn build_fretboard(scene: &mut Scene) {
    // D-shaped neck cross-section (flat top, rounded back)
    let mut neck = Mesh::new("neck", COLOR_NECK);
    let hw = (BOARD_WIDTH + 0.28) * 0.5;
    let h = NECK_DEPTH;
    let mut outline: Vec<(f32, f32)> = vec![(-hw, 0.0), (hw, 0.0), (hw, -h * 0.35)];
    let steps = 10;
    for i in 1..steps {
        // quadratic from (hw, -0.35h) via (0.98hw, -h) to (-hw, -0.35h)
        let t = i as f32 / steps as f32;
        let u = 1.0 - t;
        let x = u * u * hw + 2.0 * u * t * hw * 0.98 + t * t * (-hw);
        let y = u * u * (-h * 0.35) + 2.0 * u * t * (-h) + t * t * (-h * 0.35);
        outline.push((x, y));
    }
    outline.push((-hw, -h * 0.35));
    add_extrusion(&mut neck, &outline, -0.5, BOARD_LENGTH + 0.4);
    scene.push(neck);

    // Fretboard surface
    let mut board = Mesh::new("board", COLOR_BOARD);
    add_box(&mut board, Vec3::new(0.0, 0.03, BOARD_LENGTH / 2.0 - 0.05), Vec3::new(BOARD_WIDTH + 0.18, 0.06, BOARD_LENGTH + 0.75));
    scene.push(board);

    // Nut
    let mut nut = Mesh::new("nut", COLOR_NUT);
    add_box(&mut nut, Vec3::new(0.0, 0.08, 0.0), Vec3::new(BOARD_WIDTH + 0.2, 0.16, 0.14));
    scene.push(nut);

    // Frets
    let mut frets = Mesh::new("frets", COLOR_FRET);
    for f in 1..=FRETS_SHOWN {
        let z = fret_line_z(f);
        let left = Vec3::new(-BOARD_WIDTH / 2.0 - 0.09, 0.065, z);
        let right = Vec3::new(BOARD_WIDTH / 2.0 + 0.09, 0.065, z);
        add_cylinder(&mut frets, left, right, 0.028, 0.028, 12, true);
    }
    scene.push(frets);

    // Strings
    let mut strings = Mesh::new("strings", COLOR_STRING);
    for i in 0..STRING_COUNT {
        let x = string_x(i);
        let r = 0.012 + (STRING_COUNT - 1 - i) as f32 * 0.003; // low strings thicker
        add_cylinder(&mut strings, Vec3::new(x, STRING_Y, -0.35), Vec3::new(x, STRING_Y, BOARD_LENGTH + 0.3), r, r, 8, true);
    }
    scene.push(strings);
}

fn add_finger_mesh(scene: &mut Scene, joints: [Vec3; 4], radii: [f32; 4], name: &str) {
    let mut joints_mesh = Mesh::new(format!("{name}-joints"), COLOR_SKIN);
    for i in 0..3 {
        let a = joints[i];
        let b = joints[i + 1];
        let r_a = radii[i];
        let r_b = radii[i + 1];
        let color = if i == 0 { COLOR_SKIN_DARK } else { COLOR_SKIN };
        let mut seg = Mesh::new(format!("{name}-seg{i}"), color);
        // Slightly shorten the visible segment so spheres read as joints
        let dir = b.sub(a);
        let len = dir.length();
        if len > 1e-5 {
            let d = dir.scale(1.0 / len);
            let start = a.add(d.scale(r_a * 0.15));
            let end = b.sub(d.scale(r_b * 0.20));
            add_cylinder(&mut seg, start, end, r_a, r_b * 0.96, 14, false);
        }
        scene.push(seg);
        add_sphere(&mut joints_mesh, a, r_a, 14, 10);
    }
    // tip
    let tip = joints[3];
    let tip_r = radii[3];
    add_sphere(&mut joints_mesh, tip, tip_r, 14, 10);
    scene.push(joints_mesh);

    // nail (small flattened sphere)
    let last = joints[3];
    let prev = joints[2];
    let back = prev.sub(last).normalize();
    let nail_pos = last.add(back.scale(tip_r * 0.55)).add(Vec3::new(0.0, tip_r * 0.35, 0.0));
    let mut nail = Mesh::new(format!("{name}-nail"), COLOR_NAIL);
    add_ellipsoid(&mut nail, nail_pos, Vec3::new(tip_r * 0.58, tip_r * 0.20, tip_r * 0.49), 10, 8);
    scene.push(nail);
}

fn add_thumb_mesh(scene: &mut Scene, joints: [Vec3; 4], name: &str) {
    add_finger_mesh(scene, joints, THUMB_RADII, name);
}

pub fn build_hand(scene: &mut Scene, chord: &Chord) {
    let (fingers, thumb) = pose_hand(chord.placements, chord.hand_offset, chord.barre);
    let off = chord.hand_offset;
    // Barre chords use a different wrist position: the wrist drops lower and the
    // thumb clamps behind the neck (counter-pressure for the barre). Open chords
    // keep a more relaxed wrist with the thumb resting over/along the neck side.
    let wrist = if chord.barre { Vec3::new(-0.10, -0.20, -0.10) } else { Vec3::ZERO };

    // Palm
    let mut palm = Mesh::new("palm", COLOR_SKIN);
    add_box(&mut palm, Vec3::new(0.85 + off.x + wrist.x * 0.5, -1.15 + off.y + wrist.y * 0.4, 1.75 + off.z + wrist.z * 0.5), Vec3::new(2.5, 0.6, 2.0));
    scene.push(palm);

    let mut palm_pad = Mesh::new("palm-pad", COLOR_SKIN);
    add_ellipsoid(&mut palm_pad, Vec3::new(0.9 + off.x + wrist.x * 0.5, -1.1 + off.y + wrist.y * 0.4, 1.82 + off.z + wrist.z * 0.5), Vec3::new(1.375, 0.462, 1.155), 16, 12);
    scene.push(palm_pad);

    let mut palm_side = Mesh::new("palm-side", COLOR_SKIN);
    add_ellipsoid(&mut palm_side, Vec3::new(1.45 + off.x + wrist.x * 0.3, -0.9 + off.y + wrist.y * 0.3, 1.65 + off.z + wrist.z * 0.3), Vec3::new(0.765, 0.468, 1.125), 16, 12);
    scene.push(palm_side);

    // Wrist / forearm stub
    let mut wrist_mesh = Mesh::new("wrist", COLOR_SKIN_DARK);
    add_cylinder(&mut wrist_mesh,
        Vec3::new(0.95 + off.x + wrist.x, -1.75 + off.y + wrist.y, 2.6 + off.z + wrist.z),
        Vec3::new(0.95 + off.x + wrist.x, -1.75 + off.y + wrist.y, 4.1 + off.z + wrist.z),
        0.72, 0.8, 16, true);
    scene.push(wrist_mesh);

    // Fingers
    let names = ["finger-1", "finger-2", "finger-3", "finger-4"];
    for i in 0..4 {
        let joints = fingers[i].joints(FINGER_LENGTHS[i]);
        add_finger_mesh(scene, joints, FINGER_RADII[i], names[i]);
    }

    // Thumb
    let tj = thumb.joints();
    add_thumb_mesh(scene, tj, "thumb");
}

pub fn build_markers(scene: &mut Scene, chord: &Chord) {
    // Placement markers (green discs). Open/muted markers are text in the
    // original; we render small colored markers: green for fretted, skip text.
    let mut marks = Mesh::new("markers", COLOR_MARK);
    let mut rings = Mesh::new("marker-rings", COLOR_MARK_RING);
    for p in chord.placements {
        let z = fret_z(p.fret);
        if let Some(to) = p.barre_to_string_index {
            let x0 = string_x(p.string_index);
            let x1 = string_x(to);
            let mid_x = (x0 + x1) / 2.0;
            // barre bar
            add_box(&mut marks, Vec3::new(mid_x, 0.075, z), Vec3::new((x1 - x0).abs() + 0.28, 0.06, 0.2));
        }
        let (from, to) = match p.barre_to_string_index {
            Some(t) => (p.string_index.min(t), p.string_index.max(t)),
            None => (p.string_index, p.string_index),
        };
        for s in from..=to {
            let x = string_x(s);
            add_cylinder(&mut marks, Vec3::new(x, 0.062, z), Vec3::new(x, 0.088, z), 0.13, 0.13, 20, true);
            add_cylinder(&mut rings, Vec3::new(x, 0.088, z), Vec3::new(x, 0.096, z), 0.145, 0.145, 20, true);
        }
    }
    scene.push(marks);
    scene.push(rings);
}

pub fn build_scene(chord: &Chord) -> Scene {
    let mut scene = Scene::new();
    build_fretboard(&mut scene);
    build_hand(&mut scene, chord);
    build_markers(&mut scene, chord);
    scene
}
