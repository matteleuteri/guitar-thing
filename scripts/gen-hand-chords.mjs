#!/usr/bin/env node
// Generates the movable barre chord half of the 3D hand catalogue from two
// templates (E-shape and A-shape), and writes both the Rust consts and
// hand/web/chords.json. Run from repo root: node scripts/gen-hand-chords.mjs
import { readFile, writeFile } from "node:fs/promises";

const ROOTS = [
  ["C", 0], ["Db", 1], ["D", 2], ["Eb", 3], ["E", 4], ["F", 5],
  ["Gb", 6], ["G", 7], ["Ab", 8], ["A", 9], ["Bb", 10], ["B", 11],
];
const QUALITIES = [
  ["major", [0, 4, 7]], ["minor", [0, 3, 7]], ["7", [0, 4, 7, 10]],
  ["m7", [0, 3, 7, 10]], ["maj7", [0, 4, 7, 11]],
];
const OPEN_MIDI = [40, 45, 50, 55, 59, 64]; // E2 A2 D3 G3 B3 E4

// Offsets from the barre fret (null = muted). Placements are (string, offset, finger[, barreTo]).
const TEMPLATES = {
  "e-barre": {
    handOffset: [-0.35, 0.08, -0.10],
    barre: [0, 0, 1, 5],
    shapes: {
      major: { offsets: [0, 2, 2, 1, 0, 0], fingers: [[3, 1, 2], [2, 2, 3], [1, 2, 4]] },
      minor: { offsets: [0, 2, 2, 0, 0, 0], fingers: [[1, 2, 2], [2, 2, 3]] },
      "7":   { offsets: [0, 2, 0, 1, 0, 0], fingers: [[1, 2, 2], [3, 1, 3]] },
      "m7":  { offsets: [0, 2, 0, 0, 0, 0], fingers: [[1, 2, 2]] },
      maj7:  { offsets: [0, 2, 1, 1, 0, 0], fingers: [[3, 1, 2], [2, 1, 3], [1, 2, 4]] },
    },
  },
  "a-barre": {
    handOffset: [0, 0, 0],
    barre: [1, 0, 1, 5],
    shapes: {
      major: { offsets: [null, 0, 2, 2, 2, 0], fingers: [[2, 2, 2], [3, 2, 3], [4, 2, 4]] },
      minor: { offsets: [null, 0, 2, 2, 1, 0], fingers: [[4, 1, 2], [2, 2, 3], [3, 2, 4]] },
      "7":   { offsets: [null, 0, 2, 0, 2, 0], fingers: [[2, 2, 3], [4, 2, 4]] },
      "m7":  { offsets: [null, 0, 2, 0, 1, 0], fingers: [[4, 1, 2], [2, 2, 3]] },
      maj7:  { offsets: [null, 0, 2, 1, 2, 0], fingers: [[3, 1, 2], [2, 2, 3], [4, 2, 4]] },
    },
  },
};

const baseName = (root, quality) =>
  quality === "major" || quality === "minor" ? `${root} ${quality}` : `${root}${quality}`;

// Pick the lower-fret movable form for a root: E-shape starts on low E (pc 4),
// A-shape on the A string (pc 9).
function formFor(rootPc) {
  const e = ((rootPc - 4 + 12) % 12) || 12;
  const a = ((rootPc - 9 + 12) % 12) || 12;
  return e < a ? { variant: "e-barre", fret: e } : { variant: "a-barre", fret: a };
}

const catalogPath = new URL("../hand/web/chords.json", import.meta.url);
const existing = JSON.parse(await readFile(catalogPath, "utf8"));
const base = existing.chords.slice(0, 23).map((c) => ({ ...c, window_fret: 1 }));
const chords = [...base];
let index = chords.length;

for (const [root, rootPc] of ROOTS) {
  const { variant, fret: window } = formFor(rootPc);
  const template = TEMPLATES[variant];
  for (const [quality, intervals] of QUALITIES) {
    const spec = template.shapes[quality];
    const frets = spec.offsets.map((o) => (o == null ? null : window + o));
    const pcs = [...new Set(frets.flatMap((f, s) => (f == null ? [] : [(OPEN_MIDI[s] + f) % 12])))]
      .sort((a, b) => a - b);
    if (pcs.length !== intervals.length || !intervals.every((i) => pcs.includes((rootPc + i) % 12))) {
      throw new Error(`${root} ${quality} ${variant}@${window} spells ${pcs}, expected ${intervals.map((i) => (rootPc + i) % 12)}`);
    }
    const shape = frets.map((f) => (f == null ? "x" : String(f))).join("");
    // Fret-1 barres that reproduce an approved base shape (F, Fm, Bb, Bbm,
    // Bb7, Bbm7, Bbmaj7) are not duplicated as extra "Fingering" buttons.
    if (base.some((b) => b.root === root && b.quality === quality && b.shape === shape)) continue;
    const placements = [
      { finger: template.barre[2], string: template.barre[0], fret: window, barreTo: template.barre[3] },
      ...spec.fingers.map(([s, off, finger]) => ({ finger, string: s, fret: window + off })),
    ];
    chords.push({
      index: index++,
      id: `${root.toLowerCase()}-${quality}-${variant}`,
      name: `${baseName(root, quality)} (${variant === "e-barre" ? "E-shape" : "A-shape"})`,
      root,
      quality,
      variant,
      shape,
      barre: true,
      window_fret: window,
      handOffset: template.handOffset,
      frets,
      placements,
    });
  }
}

const json = {
  format: "guitar-thing-hand-chord-v1",
  description: "Left-hand guitar chord shapes for the 3D hand viewer. String indices are low E=0 .. high e=5. Frets are absolute (0=open). window_fret is the absolute fret shown at the left edge of the 5-fret board window (1 for the original shapes). handOffset is [x,y,z] applied to the whole hand (MCPs/palm/wrist/thumb). placements drive the fixed-length IK solver; barreTo marks a barre spanning to that string index.",
  chords,
};
await writeFile(catalogPath, JSON.stringify(json, null, 2) + "\n");

// Emit the Rust constants for the generated barre chords.
const rust = [
  "//! Generated movable barre chord catalogue (see scripts/gen-hand-chords.mjs).",
  "//! Two templates (E-shape, A-shape) copied up the neck; frets are absolute,",
  "//! window_fret frames the 5-fret board on the chord's position, and",
  "//! hand_offset is relative to that window so the hand pose is identical at every fret.",
  "",
  "use crate::chords::Chord;",
  "use crate::ik::Placement;",
  "use crate::math::Vec3;",
  "",
];
const opt = (f) => (f == null ? "None" : `Some(${f})`);
const vec = (v) => `Vec3::new(${v.map((n) => n.toFixed(2)).join(", ")})`;
const esc = (s) => s.replace(/\\/g, "\\\\").replace(/"/g, '\\"');

for (const c of chords.slice(base.length)) {
  const p = (pl) => pl.barreTo != null
    ? `Placement::barre(${pl.string}, ${pl.fret}, ${pl.finger}, ${pl.barreTo})`
    : `Placement::simple(${pl.string}, ${pl.fret}, ${pl.finger})`;
  rust.push(`const ${c.id.replace(/-/g, "_").toUpperCase()}: Chord = Chord {`);
  rust.push(`    name: "${esc(c.name)}",`);
  rust.push(`    shape: "${c.shape}",`);
  rust.push(`    frets: [${c.frets.map(opt).join(", ")}],`);
  rust.push(`    placements: &[${c.placements.map(p).join(", ")}],`);
  rust.push(`    hand_offset: ${vec(c.handOffset)},`);
  rust.push(`    barre: true,`);
  rust.push(`    window_fret: ${c.window_fret},`);
  rust.push(`};`);
  rust.push("");
}
rust.push("pub const BARRE_CHORDS: &[Chord] = &[");
for (const c of chords.slice(base.length)) {
  rust.push(`    ${c.id.replace(/-/g, "_").toUpperCase()},`);
}
rust.push("];");
rust.push("");

await writeFile(new URL("../hand/crates/hand-core/src/barre_chords.rs", import.meta.url), rust.join("\n"));
console.log(`Wrote ${chords.length} chords (${base.length} original + ${chords.length - base.length} movable barres).`);
