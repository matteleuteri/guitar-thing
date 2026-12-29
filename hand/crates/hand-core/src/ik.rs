//! Fixed-length planar IK and whole-hand accommodation.
//!
//! The solver never changes bone lengths. It searches MCP flexion angles and
//! solves the remaining 2-link chain (PIP->DIP->tip) analytically. If a target
//! is out of reach, the whole hand shifts (MCPs + palm + wrist + thumb move
//! together) rather than stretching a finger.

use crate::math::{clamp, lerp, Vec3};
use crate::skeleton::*;

const UP: Vec3 = Vec3::new(0.0, 1.0, 0.0);

/// Solve a 2-link planar IK from `pip` to `target` in the plane of `dir`.
/// Returns the absolute angles (from `dir` toward +Y) of the middle and distal
/// phalanges, or `None` if the target is outside [|l2-l3|, l2+l3].
fn solve_two_link(
    pip: Vec3,
    target: Vec3,
    dir: Vec3,
    l2: f32,
    l3: f32,
) -> Option<[f32; 2]> {
    let s = target.sub(pip).dot(dir);
    let y = target.y - pip.y;
    let vd = (s * s + y * y).sqrt();
    let min_d = (l2 - l3).abs() + 1e-4;
    let max_d = l2 + l3 - 1e-4;
    if vd < min_d || vd > max_d {
        return None;
    }
    let v_ang = y.atan2(s);
    let cos_bend = clamp((l2 * l2 + vd * vd - l3 * l3) / (2.0 * l2 * vd), -1.0, 1.0);
    // Elbow-up: DIP arches above the straight PIP->target line, so the finger
    // curls down onto the string instead of bowing up from below it.
    let a_mid = v_ang + cos_bend.acos();
    let dy = y - l2 * a_mid.sin();
    let ds = s - l2 * a_mid.cos();
    let a_dist = dy.atan2(ds);
    Some([a_mid, a_dist])
}

/// Solve a fixed-length finger from `mcp` to `target`.
/// `arch` in [0,1]: 0 = nearly flat (barre), 1 = high arched fingertip.
pub fn solve_finger(mcp: Vec3, target: Vec3, lengths: [f32; 3], arch: f32) -> FingerPose {
    let [l1, l2, l3] = lengths;
    let dx = target.x - mcp.x;
    let dz = target.z - mcp.z;
    let d = (dx * dx + dz * dz).sqrt().max(1e-5);
    let dir = Vec3::new(dx / d, 0.0, dz / d);
    let base = (target.y - mcp.y).atan2(d);
    // Higher arch lifts the proximal phalanx further above the straight line.
    let preferred = base + lerp(0.25, 1.05, clamp(arch, 0.0, 1.0));

    let mut best: Option<(f32, [f32; 3])> = None;
    for i in 0..=80 {
        let a0 = base - 0.05 + (i as f32 / 80.0) * 1.45;
        let pip = mcp.add(dir.scale(a0.cos() * l1)).add(UP.scale(a0.sin() * l1));
        let Some([a1, a2]) = solve_two_link(pip, target, dir, l2, l3) else {
            continue;
        };
        // Anatomical hinge penalties: PIP flexion (a0 - a1) and DIP flexion
        // (a1 - a2) stay positive (curling downward) and within ~100° / ~75°.
        let pip_flex = a0 - a1;
        let dip_flex = a1 - a2;
        let mut cost = (a0 - preferred) * (a0 - preferred) * 2.0;
        if pip_flex < -0.10 {
            cost += 10.0 * (-0.10 - pip_flex).powi(2);
        }
        if pip_flex > 1.85 {
            cost += 10.0 * (pip_flex - 1.85).powi(2);
        }
        if dip_flex < -0.10 {
            cost += 10.0 * (-0.10 - dip_flex).powi(2);
        }
        if dip_flex > 1.35 {
            cost += 10.0 * (dip_flex - 1.35).powi(2);
        }
        if best.map_or(true, |(bc, _)| cost < bc) {
            best = Some((cost, [a0, a1, a2]));
        }
    }
    let angles = best.map(|(_, a)| a).unwrap_or([preferred, preferred - 0.9, preferred - 1.6]);
    FingerPose { mcp, dir, angles, used: true }
}

/// Move the whole hand (offset applied identically to every MCP/palm/wrist/thumb)
/// until all used non-barre fingers can reach their targets with fixed lengths.
pub fn solve_hand_offset(
    used: &[(usize, usize, usize)], // (finger_1to4, string, fret)
    base_offset: Vec3,
    skip_fingers: &[usize],
) -> Vec3 {
    let mut off = base_offset;
    for _ in 0..16 {
        let mut changed = false;
        for &(finger, string, fret) in used {
            if skip_fingers.contains(&finger) {
                continue;
            }
            let idx = finger - 1;
            let total: f32 = FINGER_LENGTHS[idx].iter().sum();
            let max_r = total * 0.96;
            let mcp = MCP_BASE[idx].add(off);
            let target = Vec3::new(string_x(string), PRESS_Y, fret_z(fret));
            let delta = target.sub(mcp);
            let d = delta.length();
            if d > max_r {
                let pull = (d - max_r) / d;
                off = off.add(Vec3::new(delta.x * pull, delta.y * pull * 0.25, delta.z * pull));
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    off
}

/// Pose a full hand for the given chord placements and hand offset.
/// `barre_fingers` are solved with a low arch and a tip target at the low-E end
/// of the barre; all other fingers use a normal arched fretting pose.
pub fn pose_hand(
    placements: &[Placement],
    hand_offset: Vec3,
    barre: bool,
    window_fret: usize,
) -> ([FingerPose; 4], ThumbPose) {
    let mut fingers = [unused_finger_pose(1, hand_offset), unused_finger_pose(2, hand_offset),
        unused_finger_pose(3, hand_offset), unused_finger_pose(4, hand_offset)];
    let lengths = FINGER_LENGTHS;

    for p in placements {
        let idx = p.finger - 1;
        let mcp = MCP_BASE[idx].add(hand_offset);
        let z = fret_z_in(p.fret, window_fret);
        let target = if p.barre_to_string_index.is_some() {
            // Mostly flat contact along the fret toward the low-E end.
            Vec3::new(string_x(p.string_index) - 0.05, PRESS_Y, z)
        } else {
            Vec3::new(string_x(p.string_index), PRESS_Y, z)
        };
        fingers[idx] = solve_finger(mcp, target, lengths[idx], if barre && p.barre_to_string_index.is_some() { 0.15 } else { 0.80 });
    }
    separate_unused(&mut fingers);
    let barre_fret = placements.iter().find(|p| p.barre_to_string_index.is_some()).map(|p| p.fret).unwrap_or(window_fret);
    let rel_fret = barre_fret + 1 - window_fret;
    let thumb = if barre { barre_thumb_pose(hand_offset, rel_fret) } else { open_thumb_pose(hand_offset) };
    (fingers, thumb)
}

/// Translate unused fingers whole in Z to clear a fretted neighbor.
/// Used fingers never move; unused ones stay planar because MCP and the whole
/// fixed-length chain move by the same amount. The shift is capped *in total*
/// per finger across all passes (not per pass) so repeated relaxation cannot
/// drift an unused finger toward the body/screen-left across chords.
fn separate_unused(fingers: &mut [FingerPose; 4]) {
    let min_z = 0.30_f32;
    let max_total_shift = 0.12_f32;
    let mut applied = [0.0_f32; 4];
    for _pass in 0..4 {
        for i in 0..4 {
            if fingers[i].used { continue; }
            let (neighbor_idx, sign) = if i + 1 < 4 && fingers[i + 1].used {
                (i + 1, -1.0_f32)
            } else if i > 0 && fingers[i - 1].used {
                (i - 1, 1.0_f32)
            } else {
                continue;
            };
            let nj = fingers[neighbor_idx].joints(FINGER_LENGTHS[neighbor_idx]);
            let uj = fingers[i].joints(FINGER_LENGTHS[i]);
            let mut extra = 0.0_f32;
            for j in 1..3 {
                let dz = nj[j].z - (uj[j].z + applied[i] + extra);
                if dz.abs() < min_z { extra += sign * (min_z - dz.abs()); }
            }
            extra = extra.clamp(-max_total_shift - applied[i], max_total_shift - applied[i]);
            applied[i] += extra;
            fingers[i].mcp.z += extra;
        }
    }
}

/// A chord placement (ported from fret-hand.html).
#[derive(Clone, Copy, Debug)]
pub struct Placement {
    pub string_index: usize,
    pub fret: usize,
    pub finger: usize, // 1=index..4=pinky
    pub barre_to_string_index: Option<usize>,
}

impl Placement {
    pub const fn simple(string_index: usize, fret: usize, finger: usize) -> Self {
        Self { string_index, fret, finger, barre_to_string_index: None }
    }
    pub const fn barre(string_index: usize, fret: usize, finger: usize, to_string: usize) -> Self {
        Self { string_index, fret, finger, barre_to_string_index: Some(to_string) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chords::CHORDS;

    #[test]
    fn all_chords_have_fixed_segment_lengths() {
        for chord in CHORDS {
            let (fingers, thumb) = pose_hand(&chord.placements, chord.hand_offset, chord.barre, chord.window_fret);
            for (i, f) in fingers.iter().enumerate() {
                let j = f.joints(FINGER_LENGTHS[i]);
                for k in 0..3 {
                    let len = j[k + 1].sub(j[k]).length();
                    assert!((len - FINGER_LENGTHS[i][k]).abs() < 1e-4,
                        "{} finger {} segment {} length {} != {}", chord.name, i + 1, k, len, FINGER_LENGTHS[i][k]);
                }
            }
            let tj = thumb.joints();
            for k in 0..3 {
                assert!((tj[k + 1].sub(tj[k]).length() - THUMB_LENGTHS[k]).abs() < 1e-4);
            }
        }
    }

    #[test]
    fn all_fretted_tips_hit_their_frets() {
        for chord in CHORDS {
            let (fingers, _) = pose_hand(&chord.placements, chord.hand_offset, chord.barre, chord.window_fret);
            for p in chord.placements {
                if p.barre_to_string_index.is_some() { continue; }
                let j = fingers[p.finger - 1].joints(FINGER_LENGTHS[p.finger - 1]);
                let target = Vec3::new(string_x(p.string_index), PRESS_Y, fret_z_in(p.fret, chord.window_fret));
                let err = j[3].sub(target).length();
                assert!(err < 0.02, "{} finger {} tip error {}", chord.name, p.finger, err);
            }
        }
    }

    #[test]
    fn open_chords_need_no_auto_hand_offset() {
        for chord in CHORDS {
            if chord.barre { continue; }
            let used: Vec<(usize, usize, usize)> = chord.placements.iter()
                .map(|p| (p.finger, p.string_index, p.fret)).collect();
            let off = solve_hand_offset(&used, Vec3::ZERO, &[]);
            assert!(off.length() < 1e-5, "{} needed offset {:?}", chord.name, off);
        }
    }

    #[test]
    fn barre_index_is_mostly_straight_and_covers_all_barre_strings() {
        for chord in CHORDS.iter().filter(|c| c.barre) {
            let (fingers, _) = pose_hand(&chord.placements, chord.hand_offset, true, chord.window_fret);
            let j = fingers[0].joints(FINGER_LENGTHS[0]);
            let barre = chord.placements.iter().find(|p| p.barre_to_string_index.is_some()).unwrap();
            let lo = barre.string_index.min(barre.barre_to_string_index.unwrap());
            let hi = barre.string_index.max(barre.barre_to_string_index.unwrap());
            // Index runs from the high-e side past the bass end of the barre,
            // staying near the fret line.
            assert!(j[3].x < string_x(lo), "{} barre tip did not reach string {}: {:?}",
                chord.name, lo, j[3]);
            assert!(j[0].x > string_x(hi), "{} barre MCP not on high-e side", chord.name);
            assert!((j[1].z - fret_z_in(barre.fret, chord.window_fret)).abs() < 0.35
                && (j[2].z - fret_z_in(barre.fret, chord.window_fret)).abs() < 0.15,
                "{} barre not near fret {}: {:?}", chord.name, barre.fret, j);
            assert!(j[1].y < 0.65, "{} barre knuckle too high: {}", chord.name, j[1].y);
        }
    }

    #[test]
    fn unused_fingers_stay_near_base_z_and_never_kink_back() {
        for chord in CHORDS {
            let (fingers, _) = pose_hand(&chord.placements, chord.hand_offset, chord.barre, chord.window_fret);
            for (i, fp) in fingers.iter().enumerate() {
                if fp.used { continue; }
                assert!((fp.mcp.z - MCP_BASE[i].z).abs() <= 0.13,
                    "{} unused finger {} drifted to z={}", chord.name, i + 1, fp.mcp.z);
                let j = fp.joints(FINGER_LENGTHS[i]);
                let side = Vec3::new(-fp.dir.z, 0.0, fp.dir.x);
                for k in 0..3 {
                    let seg = j[k + 1].sub(j[k]);
                    assert!(seg.dot(side).abs() < 1e-4, "{} unused finger {} bent sideways",
                        chord.name, i + 1);
                    assert!(seg.dot(fp.dir) > 0.0, "{} unused finger {} segment {} kinks backward",
                        chord.name, i + 1, k);
                }
            }
        }
    }

    #[test]
    fn finger_pose_is_planar() {
        // Both PIP and DIP lie in the vertical plane through MCP along `dir`.
        for chord in CHORDS {
            let (fingers, _) = pose_hand(&chord.placements, chord.hand_offset, chord.barre, chord.window_fret);
            for (i, fp) in fingers.iter().enumerate() {
                let j = fp.joints(FINGER_LENGTHS[i]);
                let side = Vec3::new(-fp.dir.z, 0.0, fp.dir.x);
                for p in &j[1..] {
                    assert!(p.sub(fp.mcp).dot(side).abs() < 1e-4,
                        "{} finger {} bent sideways", chord.name, i + 1);
                }
            }
        }
    }
}
