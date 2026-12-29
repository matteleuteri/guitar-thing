//! Fixed-length hand skeleton.
//!
//! Anatomical basis: a human digit's phalanges are rigid bones; posing changes
//! joint angles, never bone lengths. Each non-thumb finger is modeled as three
//! fixed segments (proximal, middle, distal) with MCP/PIP/DIP hinge-like flexion
//! in one vertical plane. The thumb has three fixed segments (metacarpal,
//! proximal, distal) and its own pose.
//!
//! Units are the stylized fretboard units of the original page:
//!   string spacing 0.36, fret spacing 0.82, board top y=0.

use crate::math::Vec3;

pub const STRING_COUNT: usize = 6;
pub const FRETS_SHOWN: usize = 5;
pub const STRING_SPACING: f32 = 0.36;
pub const FRET_SPACING: f32 = 0.82;
pub const BOARD_WIDTH: f32 = (STRING_COUNT as f32 - 1.0) * STRING_SPACING; // 1.80
pub const BOARD_LENGTH: f32 = FRETS_SHOWN as f32 * FRET_SPACING;           // 4.10
/// Headstock proportions from the user's Blender edit of the exported GLB:
/// the 1.35 stub was stretched ~3.12× longer, the pegs spread down its length,
/// and the strings extended to the far peg pair. Values are relative to the
/// real nut (`nut_z_in`); the peg spheres stay round rather than object-scaled.
pub const HEADSTOCK_LENGTH: f32 = 4.055;
pub const HEADSTOCK_PEG_START: f32 = 0.845;
pub const HEADSTOCK_PEG_SPACING: f32 = 1.247;
pub const STRING_HEAD_REACH: f32 = 3.113;
pub const NECK_DEPTH: f32 = 0.62;
pub const STRING_Y: f32 = 0.11;
pub const PRESS_Y: f32 = 0.17;
pub const TUNING: [&str; STRING_COUNT] = ["E2", "A2", "D3", "G3", "B3", "E4"];

pub fn string_x(index: usize) -> f32 {
    (index as f32 - (STRING_COUNT as f32 - 1.0) / 2.0) * STRING_SPACING
}

pub fn fret_z(fret: usize) -> f32 {
    (fret as f32 - 0.5) * FRET_SPACING
}

pub fn fret_line_z(fret: usize) -> f32 {
    fret as f32 * FRET_SPACING
}

/// An absolute fret's Z within a 5-fret board window starting at `window_fret`.
/// For `window_fret == 1` this is identical to `fret_z`; for higher frets the
/// window's first fret sits where fret 1 sits on the open board, so a movable
/// barre shape keeps the exact same hand pose at every position on the neck.
pub fn fret_z_in(fret: usize, window_fret: usize) -> f32 {
    let rel = fret as isize + 1 - window_fret as isize;
    (rel as f32 - 0.5) * FRET_SPACING
}

pub fn fret_line_z_in(fret: usize, window_fret: usize) -> f32 {
    let rel = fret as isize + 1 - window_fret as isize;
    rel as f32 * FRET_SPACING
}

/// Relative Z of the real nut (the fret-0 line) within `window_fret`'s window.
pub fn nut_z_in(window_fret: usize) -> f32 {
    fret_line_z_in(0, window_fret)
}

/// MCP bases on the +X (high-e) side of the neck, from the original model.
pub const MCP_BASE: [Vec3; 4] = [
    Vec3::new(1.75, -0.40, 0.95), // 1 index
    Vec3::new(1.65, -0.40, 1.50), // 2 middle
    Vec3::new(1.50, -0.40, 2.00), // 3 ring
    Vec3::new(1.30, -0.40, 2.50), // 4 pinky
];

/// Fixed phalanx lengths [proximal, middle, distal] per finger (1..=4).
/// Calibrated to the median total chain length the approved open-chord shapes
/// used, with an anatomical ~45:33:22 proportion. These are CONSTANT: posing
/// never scales them.
pub const FINGER_LENGTHS: [[f32; 3]; 4] = [
    [1.18, 0.86, 0.57], // index  (2.61)
    [1.30, 0.96, 0.64], // middle (2.90)
    [1.26, 0.92, 0.62], // ring   (2.80)
    [1.08, 0.79, 0.53], // pinky  (2.40)
];

pub const FINGER_RADII: [[f32; 4]; 4] = [
    [0.240, 0.210, 0.175, 0.155], // index
    [0.245, 0.215, 0.180, 0.155], // middle
    [0.235, 0.205, 0.170, 0.150], // ring
    [0.210, 0.180, 0.155, 0.140], // pinky
];

/// Thumb segments: [metacarpal, proximal, distal], and radii.
/// Lengths are the fixed bone lengths measured from the approved open-chord
/// thumb joints CMC(0.30,-1.10,1.45) -> (-0.65,-0.90,1.35) ->
/// (-1.65,-0.40,1.45) -> (-1.45,0.10,1.95). Posing rotates these rigid
/// segments in 3D; it never rescales them.
pub const THUMB_LENGTHS: [f32; 3] = [0.97596106, 1.12249722, 0.73484692];
pub const THUMB_RADII: [f32; 4] = [0.27, 0.23, 0.20, 0.175];
pub const THUMB_CMC: Vec3 = Vec3::new(0.30, -1.10, 1.45);

/// A finger posed by joint angles in its vertical plane.
/// `dir` is the horizontal (XZ) direction from MCP toward the fingertip.
/// `angles[0..3]` are absolute angles (radians) from `dir` toward +Y for the
/// proximal, middle and distal phalanges. Because segment lengths are fixed,
/// any angle triple yields a physically valid, unstretched finger.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FingerPose {
    pub mcp: Vec3,
    pub dir: Vec3,
    pub angles: [f32; 3],
    pub used: bool,
}

impl FingerPose {
    pub fn joints(&self, lengths: [f32; 3]) -> [Vec3; 4] {
        let up = Vec3::new(0.0, 1.0, 0.0);
        let seg = |angle: f32, len: f32| {
            self.dir.scale(angle.cos() * len).add(up.scale(angle.sin() * len))
        };
        let p1 = self.mcp.add(seg(self.angles[0], lengths[0]));
        let p2 = p1.add(seg(self.angles[1], lengths[1]));
        let p3 = p2.add(seg(self.angles[2], lengths[2]));
        [self.mcp, p1, p2, p3]
    }
}

/// Deterministic relaxed curl for an unused finger (fixed lengths, planar).
/// Stands almost vertically alongside the hand, echoing the approved pushed
/// silhouette (just taller, because the phalanx lengths are fixed). `dir` is
/// edge-on to the default camera azimuth and points toward the palm (-X, -Z),
/// so there is no screen-left/right lean; angles stay near π/2 and decrease
/// slightly, giving only a tiny inward tip bend toward the palm.
pub fn unused_finger_pose(finger: usize, hand_offset: Vec3) -> FingerPose {
    let idx = finger.saturating_sub(1).min(3);
    FingerPose {
        mcp: MCP_BASE[idx].add(hand_offset),
        dir: Vec3::new(-0.64421769, 0.0, -0.76484219).normalize(), // (-sin 0.7, 0, -cos 0.7)
        angles: [1.57, 1.52, 1.35],
        used: false,
    }
}

impl FingerPose {
    pub fn with_offset(mut self, offset: Vec3) -> Self {
        self.mcp = self.mcp.add(offset);
        self
    }
}

/// Thumb pose: three fixed 3D segment directions (non-planar, like a real
/// thumb). Each direction is a unit vector; bone lengths come from
/// `THUMB_LENGTHS` and never change.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThumbPose {
    pub cmc: Vec3,
    pub dirs: [Vec3; 3],
}

impl ThumbPose {
    pub fn joints(&self) -> [Vec3; 4] {
        let p1 = self.cmc.add(self.dirs[0].scale(THUMB_LENGTHS[0]));
        let p2 = p1.add(self.dirs[1].scale(THUMB_LENGTHS[1]));
        let p3 = p2.add(self.dirs[2].scale(THUMB_LENGTHS[2]));
        [self.cmc, p1, p2, p3]
    }
}

/// Default thumb wrapping around the side of the neck (open chords).
/// The segment vectors are the exact differences of the approved pushed
/// open-thumb joints, so zero-offset open chords reproduce that silhouette
/// while keeping the same fixed bone lengths in every chord.
pub const OPEN_THUMB_SEGMENTS: [Vec3; 3] = [
    Vec3::new(-0.95, 0.20, -0.10),
    Vec3::new(-1.00, 0.50, 0.10),
    Vec3::new(0.20, 0.50, 0.50),
];

pub fn open_thumb_pose(hand_offset: Vec3) -> ThumbPose {
    ThumbPose {
        cmc: THUMB_CMC.add(hand_offset),
        dirs: [
            OPEN_THUMB_SEGMENTS[0].normalize(),
            OPEN_THUMB_SEGMENTS[1].normalize(),
            OPEN_THUMB_SEGMENTS[2].normalize(),
        ],
    }
}

/// Barre thumb: presses the back of the neck opposite the barring index.
/// Barre chords use a fundamentally different wrist/hand position than open
/// chords: the thumb clamps the middle of the neck back to provide counter-
/// pressure while the index barres. We model that as a 3-segment fixed-length
/// wrap from the (offset) CMC to a contact point on the neck back.
/// `rel_fret` is the barre's fret relative to the board window (1 = window's first fret).
pub fn barre_thumb_pose(hand_offset: Vec3, rel_fret: usize) -> ThumbPose {
    let cmc = THUMB_CMC.add(hand_offset);
    let target = Vec3::new(-0.05, -0.44, fret_z(rel_fret));
    // Bend hint: wrap under the neck (downward, slightly toward bass/nut) so
    // the thumb comes around the back rather than cutting through the neck.
    let bend = Vec3::new(-0.2, -1.0, -0.3);
    let dirs = solve_thumb_dirs(cmc, target, bend);
    ThumbPose { cmc, dirs }
}

fn solve_thumb_dirs(cmc: Vec3, target: Vec3, bend: Vec3) -> [Vec3; 3] {
    let to_t = target.sub(cmc);
    let d = to_t.length().max(1e-5);
    let total = THUMB_LENGTHS[0] + THUMB_LENGTHS[1] + THUMB_LENGTHS[2];
    let target = if d > total * 0.98 {
        cmc.add(to_t.scale((total * 0.98) / d))
    } else {
        target
    };
    let to_t = target.sub(cmc);
    let dir = to_t.normalize();
    // Bend direction, orthogonalized against dir.
    let b = bend.sub(dir.scale(bend.dot(dir)));
    let bl = b.length();
    let b = if bl < 1e-6 { Vec3::new(0.0, 1.0, 0.0) } else { b.scale(1.0 / bl) };

    // First segment: blend toward target with a downward wrap.
    let alpha = 0.55;
    let d1 = dir.scale(1.0 - alpha).add(b.scale(alpha)).normalize();
    let p1 = cmc.add(d1.scale(THUMB_LENGTHS[0]));

    // Remaining 2-link from p1 to target.
    let rem = target.sub(p1);
    let rd = rem.length().max(1e-5);
    let l2 = THUMB_LENGTHS[1];
    let l3 = THUMB_LENGTHS[2];
    let rd2 = rd.clamp((l2 - l3).abs() + 1e-4, l2 + l3 - 1e-4);
    let rem = rem.scale(rd2 / rd);
    let rem_dir = rem.normalize();
    let b2 = b.sub(rem_dir.scale(b.dot(rem_dir)));
    let b2l = b2.length();
    let b2 = if b2l < 1e-6 { Vec3::new(0.0, 1.0, 0.0) } else { b2.scale(1.0 / b2l) };
    let cos_a = ((l2 * l2 + rd2 * rd2 - l3 * l3) / (2.0 * l2 * rd2)).clamp(-1.0, 1.0);
    let sin_a = (1.0 - cos_a * cos_a).max(0.0).sqrt();
    let d2 = rem_dir.scale(cos_a).add(b2.scale(-sin_a)).normalize();
    let p2 = p1.add(d2.scale(l2));
    let p3_target = p1.add(rem);
    let d3 = p3_target.sub(p2).normalize();
    [d1, d2, d3]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn finger_joints_have_fixed_lengths() {
        let pose = unused_finger_pose(1, Vec3::ZERO);
        let j = pose.joints(FINGER_LENGTHS[0]);
        for i in 0..3 {
            assert!((j[i + 1].sub(j[i]).length() - FINGER_LENGTHS[0][i]).abs() < 1e-5);
        }
    }
    #[test]
    fn thumb_joints_have_fixed_lengths() {
        for pose in [open_thumb_pose(Vec3::ZERO), barre_thumb_pose(Vec3::ZERO, 1)] {
            let j = pose.joints();
            for i in 0..3 {
                assert!((j[i + 1].sub(j[i]).length() - THUMB_LENGTHS[i]).abs() < 1e-5);
            }
            for d in pose.dirs {
                assert!((d.length() - 1.0).abs() < 1e-5);
            }
        }
    }

    #[test]
    fn higher_windows_extend_the_neck_toward_the_nut() {
        assert!(nut_z_in(1).abs() < 1e-4);
        assert!(nut_z_in(5) < nut_z_in(1)); // nut lies behind the framed window
        assert!((fret_z_in(5, 5) - fret_z_in(1, 1)).abs() < 1e-4);
        assert!(fret_z_in(1, 7) < fret_z_in(4, 7)); // head-side frets remain before the window
        assert!((fret_line_z_in(0, 7) - nut_z_in(7)).abs() < 1e-4);
    }

    #[test]
    fn open_thumb_matches_approved_pushed_joints() {
        let j = open_thumb_pose(Vec3::ZERO).joints();
        let expected = [
            Vec3::new(0.30, -1.10, 1.45),
            Vec3::new(-0.65, -0.90, 1.35),
            Vec3::new(-1.65, -0.40, 1.45),
            Vec3::new(-1.45, 0.10, 1.95),
        ];
        for i in 0..4 {
            assert!(j[i].sub(expected[i]).length() < 1e-4,
                "open thumb joint {} = {:?}, expected {:?}", i, j[i], expected[i]);
        }
    }

    #[test]
    fn barre_thumb_presses_behind_neck() {
        // Barre thumb must clamp the back of the neck (y below board, near neck
        // center x, near the barred fret) — not float off to the side.
        for (name, offset, fret) in [
            ("F", Vec3::new(-0.35, 0.08, -0.10), 1usize),
            ("Bb", Vec3::ZERO, 1usize),
        ] {
            let pose = barre_thumb_pose(offset, fret);
            let j = pose.joints();
            let tip = j[3];
            assert!(tip.y < -0.25 && tip.y > -0.75,
                "{name} barre thumb tip not behind neck (y): {tip:?}");
            assert!(tip.x > -0.8 && tip.x < 0.6,
                "{name} barre thumb tip x out of neck range: {tip:?}");
            assert!((tip.z - fret_z(fret)).abs() < 0.8,
                "{name} barre thumb tip not near fret {fret}: {tip:?}");
            // The thumb should approach from below/behind, not from above the board.
            assert!(j[1].y < 0.0, "{name} barre thumb joint 1 above board: {:?}", j[1]);
        }
    }

    #[test]
    fn unused_finger_stands_lifted_with_tiny_inward_tip_bend() {
        // Default viewer camera-right is (cos 0.7, 0, -sin 0.7); the unused
        // finger's vertical plane is perpendicular to it in XZ, so it has no
        // screen-left or screen-right lean in the default view.
        let cam_right = Vec3::new(0.7_f32.cos(), 0.0, -0.7_f32.sin());
        for finger in 1..=4 {
            let pose = unused_finger_pose(finger, Vec3::ZERO);
            assert!(pose.dir.dot(cam_right).abs() < 1e-4,
                "unused finger {} plane not edge-on to default view", finger);
            assert!(pose.dir.x < 0.0 && pose.dir.z < 0.0,
                "unused finger {} plane does not point toward the palm", finger);
            let j = pose.joints(FINGER_LENGTHS[finger - 1]);
            for k in 0..3 {
                assert!(j[k + 1].y > j[k].y + 0.1,
                    "unused finger {} segment {} does not rise", finger, k);
            }
            assert!(j[3].y > 1.9, "unused finger {} tip too low: {}", finger, j[3].y);
            // Near-vertical angles decreasing slightly: a small inward bend,
            // never a lateral arc or a backward kink.
            assert!(pose.angles[0] > pose.angles[1] && pose.angles[1] > pose.angles[2]
                && pose.angles[2] > 1.2, "unused finger {} bend not small/inward", finger);
            let side = Vec3::new(-pose.dir.z, 0.0, pose.dir.x);
            for k in 0..3 {
                let seg = j[k + 1].sub(j[k]);
                assert!(seg.dot(side).abs() < 1e-4, "unused finger {} bent sideways", finger);
                assert!(pose.angles[k].cos() > 0.0,
                    "unused finger {} segment {} kinks backward", finger, k);
            }
        }
    }
}
