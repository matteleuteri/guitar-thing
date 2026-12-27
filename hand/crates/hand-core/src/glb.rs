//! Minimal glTF 2.0 / GLB exporter for a `Scene`.
//!
//! Produces a single .glb with one node per mesh, PBR metallic-roughness
//! materials (baseColorFactor only), POSITION/NORMAL/indices accessors, and a
//! single binary buffer. No textures, no extensions.

use crate::mesh::Scene;

fn pad4(v: usize) -> usize { (4 - (v % 4)) % 4 }

fn push_u32_le(out: &mut Vec<u8>, v: u32) { out.extend_from_slice(&v.to_le_bytes()); }
fn push_f32_le(out: &mut Vec<u8>, v: f32) { out.extend_from_slice(&v.to_le_bytes()); }

fn json_escape(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 2);
    o.push('"');
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            _ => o.push(c),
        }
    }
    o.push('"');
    o
}

/// Export a scene as GLB bytes.
pub fn export_glb(scene: &Scene) -> Vec<u8> {
    // Binary buffer layout per mesh: positions (f32x3), normals (f32x3), indices (u32).
    // All padded to 4-byte alignment.
    let mut bin: Vec<u8> = Vec::new();
    struct View {
        pos_off: usize, pos_len: usize,
        norm_off: usize, norm_len: usize,
        idx_off: usize, idx_len: usize,
        idx_count: usize,
        vtx_count: usize,
        min: [f32; 3], max: [f32; 3],
    }
    let mut views: Vec<View> = Vec::new();

    for m in &scene.meshes {
        let vtx_count = m.positions.len() / 3;
        let mut min = [f32::INFINITY; 3];
        let mut max = [f32::NEG_INFINITY; 3];
        for i in 0..vtx_count {
            for k in 0..3 {
                let v = m.positions[i * 3 + k];
                if v < min[k] { min[k] = v; }
                if v > max[k] { max[k] = v; }
            }
        }
        if vtx_count == 0 { min = [0.0; 3]; max = [0.0; 3]; }

        let pos_off = bin.len();
        for &v in &m.positions { push_f32_le(&mut bin, v); }
        let pos_len = bin.len() - pos_off;
        bin.extend(std::iter::repeat(0u8).take(pad4(bin.len())));

        let norm_off = bin.len();
        for &v in &m.normals { push_f32_le(&mut bin, v); }
        let norm_len = bin.len() - norm_off;
        bin.extend(std::iter::repeat(0u8).take(pad4(bin.len())));

        // indices need 4-byte alignment (u32) — already aligned if we padded
        let idx_off = bin.len();
        for &i in &m.indices { push_u32_le(&mut bin, i); }
        let idx_len = bin.len() - idx_off;
        bin.extend(std::iter::repeat(0u8).take(pad4(bin.len())));

        views.push(View { pos_off, pos_len, norm_off, norm_len, idx_off, idx_len, idx_count: m.indices.len(), vtx_count, min, max });
    }

    // Build JSON.
    let mut buffer_views = String::from("[");
    let mut accessors = String::from("[");
    let mut meshes_json = String::from("[");
    let mut nodes = String::from("[");
    let mut materials = String::from("[");
    let mut scene_nodes = String::from("[");

    for (mi, m) in scene.meshes.iter().enumerate() {
        let v = &views[mi];
        let bv_base = mi * 3;
        let acc_base = mi * 3;
        if mi > 0 { buffer_views.push(','); accessors.push(','); meshes_json.push(','); nodes.push(','); materials.push(','); scene_nodes.push(','); }

        // bufferViews: pos, norm, idx
        buffer_views.push_str(&format!(
            "{{\"buffer\":0,\"byteOffset\":{},\"byteLength\":{},\"target\":34962}}",
            v.pos_off, v.pos_len
        ));
        buffer_views.push_str(&format!(
            ",{{\"buffer\":0,\"byteOffset\":{},\"byteLength\":{},\"target\":34962}}",
            v.norm_off, v.norm_len
        ));
        buffer_views.push_str(&format!(
            ",{{\"buffer\":0,\"byteOffset\":{},\"byteLength\":{},\"target\":34963}}",
            v.idx_off, v.idx_len
        ));

        // accessors
        accessors.push_str(&format!(
            "{{\"bufferView\":{},\"componentType\":5126,\"count\":{},\"type\":\"VEC3\",\"min\":[{},{},{}],\"max\":[{},{},{}]}}",
            bv_base, v.vtx_count, v.min[0], v.min[1], v.min[2], v.max[0], v.max[1], v.max[2]
        ));
        accessors.push_str(&format!(
            ",{{\"bufferView\":{},\"componentType\":5126,\"count\":{},\"type\":\"VEC3\"}}",
            bv_base + 1, v.vtx_count
        ));
        accessors.push_str(&format!(
            ",{{\"bufferView\":{},\"componentType\":5125,\"count\":{},\"type\":\"SCALAR\"}}",
            bv_base + 2, v.idx_count
        ));

        let c = m.color;
        materials.push_str(&format!(
            "{{\"name\":{},\"pbrMetallicRoughness\":{{\"baseColorFactor\":[{},{},{},{}],\"metallicFactor\":0.05,\"roughnessFactor\":0.55}},\"doubleSided\":true}}",
            json_escape(&format!("mat-{}", m.name)), c[0], c[1], c[2], c[3]
        ));

        meshes_json.push_str(&format!(
            "{{\"name\":{},\"primitives\":[{{\"attributes\":{{\"POSITION\":{},\"NORMAL\":{}}},\"indices\":{},\"material\":{}}}]}}",
            json_escape(&m.name), acc_base, acc_base + 1, acc_base + 2, mi
        ));

        nodes.push_str(&format!("{{\"name\":{},\"mesh\":{}}}", json_escape(&m.name), mi));
        scene_nodes.push_str(&format!("{}", mi));
    }

    buffer_views.push(']');
    accessors.push(']');
    meshes_json.push(']');
    nodes.push(']');
    materials.push(']');
    scene_nodes.push(']');

    let json = format!(
        "{{\"asset\":{{\"version\":\"2.0\",\"generator\":\"hand-core\"}},\"scene\":0,\"scenes\":[{{\"name\":\"Hand\",\"nodes\":{}}}],\"nodes\":{},\"meshes\":{},\"materials\":{},\"accessors\":{},\"bufferViews\":{},\"buffers\":[{{\"byteLength\":{}}}]}}",
        scene_nodes, nodes, meshes_json, materials, accessors, buffer_views, bin.len()
    );
    let mut json_bytes = json.into_bytes();
    while json_bytes.len() % 4 != 0 { json_bytes.push(b' '); }

    let total_len = 12 + 8 + json_bytes.len() + 8 + bin.len();
    let mut out: Vec<u8> = Vec::with_capacity(total_len);
    // GLB header
    push_u32_le(&mut out, 0x46546C67); // glTF
    push_u32_le(&mut out, 2); // version
    push_u32_le(&mut out, total_len as u32);
    // JSON chunk
    push_u32_le(&mut out, json_bytes.len() as u32);
    push_u32_le(&mut out, 0x4E4F534A); // JSON
    out.extend_from_slice(&json_bytes);
    // BIN chunk
    push_u32_le(&mut out, bin.len() as u32);
    push_u32_le(&mut out, 0x004E4942); // BIN\0
    out.extend_from_slice(&bin);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::build_scene;
    use crate::chords::CHORDS;

    #[test]
    fn glb_has_valid_header() {
        let scene = build_scene(&CHORDS[0]);
        let bytes = export_glb(&scene);
        assert!(bytes.len() > 100);
        assert_eq!(&bytes[0..4], b"glTF");
        let version = u32::from_le_bytes(bytes[4..8].try_into().unwrap());
        assert_eq!(version, 2);
        let total = u32::from_le_bytes(bytes[8..12].try_into().unwrap());
        assert_eq!(total as usize, bytes.len());
    }
}
