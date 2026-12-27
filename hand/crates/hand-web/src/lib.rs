use wasm_bindgen::prelude::*;
use hand_core::{build_scene, export_glb, CHORDS};

#[wasm_bindgen]
pub fn chord_count() -> usize {
    CHORDS.len()
}

#[wasm_bindgen]
pub fn chord_name(index: usize) -> String {
    CHORDS.get(index).map(|c| c.name.to_string()).unwrap_or_default()
}

#[wasm_bindgen]
pub fn chord_shape(index: usize) -> String {
    CHORDS.get(index).map(|c| c.shape.to_string()).unwrap_or_default()
}

/// JSON: array of 6 values, low E -> high e. null=muted, 0=open, n=fret.
#[wasm_bindgen]
pub fn chord_frets_json(index: usize) -> String {
    let Some(c) = CHORDS.get(index) else { return "[]".to_string(); };
    let mut out = String::from("[");
    for (i, f) in c.frets.iter().enumerate() {
        if i > 0 { out.push(','); }
        match f {
            None => out.push_str("null"),
            Some(n) => out.push_str(&n.to_string()),
        }
    }
    out.push(']');
    out
}

fn finger_name(n: usize) -> &'static str {
    match n { 1 => "index", 2 => "middle", 3 => "ring", 4 => "pinky", _ => "?" }
}

/// Human-readable placement text (matches the original page's meta line).
#[wasm_bindgen]
pub fn chord_placements_text(index: usize) -> String {
    let Some(c) = CHORDS.get(index) else { return String::new(); };
    let names = ["E2", "A2", "D3", "G3", "B3", "E4"];
    let mut parts: Vec<String> = Vec::new();
    for p in c.placements {
        if let Some(to) = p.barre_to_string_index {
            let lo = p.string_index.min(to);
            let hi = p.string_index.max(to);
            parts.push(format!("finger {} ({}) \u{2192} barre strings {}\u{2013}{} fret {}",
                p.finger, finger_name(p.finger), names[lo], names[hi], p.fret));
        } else {
            parts.push(format!("finger {} ({}) \u{2192} string {} fret {}",
                p.finger, finger_name(p.finger), names[p.string_index], p.fret));
        }
    }
    parts.join(" \u{00b7} ")
}

#[wasm_bindgen]
pub struct HandScene {
    scene: hand_core::mesh::Scene,
}

#[wasm_bindgen]
impl HandScene {
    #[wasm_bindgen(constructor)]
    pub fn new(chord_index: usize) -> HandScene {
        let chord = CHORDS.get(chord_index).unwrap_or(&CHORDS[0]);
        HandScene { scene: build_scene(chord) }
    }

    pub fn mesh_count(&self) -> usize { self.scene.meshes.len() }

    pub fn mesh_name(&self, i: usize) -> String {
        self.scene.meshes.get(i).map(|m| m.name.clone()).unwrap_or_default()
    }

    pub fn mesh_positions(&self, i: usize) -> Vec<f32> {
        self.scene.meshes.get(i).map(|m| m.positions.clone()).unwrap_or_default()
    }

    pub fn mesh_normals(&self, i: usize) -> Vec<f32> {
        self.scene.meshes.get(i).map(|m| m.normals.clone()).unwrap_or_default()
    }

    pub fn mesh_indices(&self, i: usize) -> Vec<u32> {
        self.scene.meshes.get(i).map(|m| m.indices.clone()).unwrap_or_default()
    }

    pub fn mesh_color(&self, i: usize) -> Vec<f32> {
        self.scene.meshes.get(i).map(|m| m.color.to_vec()).unwrap_or_else(|| vec![1.0,1.0,1.0,1.0])
    }
}

#[wasm_bindgen]
pub fn chord_glb(index: usize) -> Vec<u8> {
    let chord = CHORDS.get(index).unwrap_or(&CHORDS[0]);
    export_glb(&build_scene(chord))
}

#[wasm_bindgen]
pub fn chord_labels_json(index: usize) -> String {
    let chord = CHORDS.get(index).unwrap_or(&CHORDS[0]);
    hand_core::labels_json(chord)
}
