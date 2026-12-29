//! Text label descriptors for fret numbers, finger numbers, and open/mute markers.
//! The viewer turns these into Canvas2D textured billboards (no font assets).

use crate::chords::Chord;
use crate::math::Vec3;
use crate::skeleton::*;

#[derive(Clone, Debug)]
pub struct Label {
    pub text: String,
    pub color: [f32; 3], // rgb 0..1
    pub pos: Vec3,
    pub scale: f32,
    pub bold: bool,
}

pub fn build_labels(chord: &Chord) -> Vec<Label> {
    let mut out = Vec::new();
    let window = chord.window_fret;
    // Absolute fret numbers on the low-E side of the neck, continuing a few
    // frets toward the head so the neck's orientation is always readable.
    let first_label = window.saturating_sub(3).max(1);
    for f in first_label..window + FRETS_SHOWN {
        out.push(Label {
            text: f.to_string(),
            color: [0.682, 0.722, 0.769],
            pos: Vec3::new(-BOARD_WIDTH / 2.0 - 0.45, 0.05, fret_line_z_in(f, window) - FRET_SPACING / 2.0),
            scale: 0.45,
            bold: false,
        });
    }
    // Open (○) and muted (×) markers near the real nut only
    if window == 1 {
        for (s, fret) in chord.frets.iter().enumerate() {
            let (text, color) = match fret {
                None => ("\u{00d7}", [1.0, 0.541, 0.541]),
                Some(0) => ("\u{25cb}", [0.561, 0.843, 0.659]),
                _ => continue,
            };
            out.push(Label {
                text: text.to_string(),
                color,
                pos: Vec3::new(string_x(s), 0.14, -0.62),
                scale: 0.36,
                bold: true,
            });
        }
    }
    // Finger numbers above placement markers
    for p in chord.placements {
        let x = if let Some(to) = p.barre_to_string_index {
            (string_x(p.string_index) + string_x(to)) * 0.5
        } else {
            string_x(p.string_index)
        };
        out.push(Label {
            text: p.finger.to_string(),
            color: [1.0, 1.0, 1.0],
            pos: Vec3::new(x, 0.30, fret_z_in(p.fret, window)),
            scale: 0.28,
            bold: true,
        });
    }
    out
}

/// Compact JSON for wasm-bindgen consumption.
pub fn labels_json(chord: &Chord) -> String {
    let mut o = String::from("[");
    for (i, l) in build_labels(chord).iter().enumerate() {
        if i > 0 { o.push(','); }
        let t = l.text.replace('\\', "\\\\").replace('"', "\\\"");
        o.push_str(&format!(
            "{{\"text\":\"{}\",\"color\":[{},{},{}],\"pos\":[{},{},{}],\"scale\":{},\"bold\":{}}}",
            t, l.color[0], l.color[1], l.color[2],
            l.pos.x, l.pos.y, l.pos.z, l.scale, l.bold
        ));
    }
    o.push(']');
    o
}
