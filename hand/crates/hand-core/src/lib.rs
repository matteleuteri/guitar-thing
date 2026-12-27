pub mod math;
pub mod skeleton;
pub mod ik;
pub mod chords;
pub mod mesh;
pub mod glb;
pub mod labels;

pub use chords::{Chord, CHORDS, Frets};
pub use ik::{pose_hand, solve_finger, solve_hand_offset, Placement};
pub use math::{Mat4, Vec3};
pub use mesh::{build_scene, Scene, Mesh};
pub use glb::export_glb;
pub use labels::{build_labels, labels_json, Label};
pub use skeleton::*;
