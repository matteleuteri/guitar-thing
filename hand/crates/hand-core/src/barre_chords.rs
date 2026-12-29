//! Generated movable barre chord catalogue (see scripts/gen-hand-chords.mjs).
//! Two templates (E-shape, A-shape) copied up the neck; frets are absolute,
//! window_fret frames the 5-fret board on the chord's position, and
//! hand_offset is relative to that window so the hand pose is identical at every fret.

use crate::chords::Chord;
use crate::ik::Placement;
use crate::math::Vec3;

const C_MAJOR_A_BARRE: Chord = Chord {
    name: "C major (A-shape)",
    shape: "x35553",
    frets: [None, Some(3), Some(5), Some(5), Some(5), Some(3)],
    placements: &[Placement::barre(1, 3, 1, 5), Placement::simple(2, 5, 2), Placement::simple(3, 5, 3), Placement::simple(4, 5, 4)],
    hand_offset: Vec3::new(0.00, 0.00, 0.00),
    barre: true,
    window_fret: 3,
};

const C_MINOR_A_BARRE: Chord = Chord {
    name: "C minor (A-shape)",
    shape: "x35543",
    frets: [None, Some(3), Some(5), Some(5), Some(4), Some(3)],
    placements: &[Placement::barre(1, 3, 1, 5), Placement::simple(4, 4, 2), Placement::simple(2, 5, 3), Placement::simple(3, 5, 4)],
    hand_offset: Vec3::new(0.00, 0.00, 0.00),
    barre: true,
    window_fret: 3,
};

const C_7_A_BARRE: Chord = Chord {
    name: "C7 (A-shape)",
    shape: "x35353",
    frets: [None, Some(3), Some(5), Some(3), Some(5), Some(3)],
    placements: &[Placement::barre(1, 3, 1, 5), Placement::simple(2, 5, 3), Placement::simple(4, 5, 4)],
    hand_offset: Vec3::new(0.00, 0.00, 0.00),
    barre: true,
    window_fret: 3,
};

const C_M7_A_BARRE: Chord = Chord {
    name: "Cm7 (A-shape)",
    shape: "x35343",
    frets: [None, Some(3), Some(5), Some(3), Some(4), Some(3)],
    placements: &[Placement::barre(1, 3, 1, 5), Placement::simple(4, 4, 2), Placement::simple(2, 5, 3)],
    hand_offset: Vec3::new(0.00, 0.00, 0.00),
    barre: true,
    window_fret: 3,
};

const C_MAJ7_A_BARRE: Chord = Chord {
    name: "Cmaj7 (A-shape)",
    shape: "x35453",
    frets: [None, Some(3), Some(5), Some(4), Some(5), Some(3)],
    placements: &[Placement::barre(1, 3, 1, 5), Placement::simple(3, 4, 2), Placement::simple(2, 5, 3), Placement::simple(4, 5, 4)],
    hand_offset: Vec3::new(0.00, 0.00, 0.00),
    barre: true,
    window_fret: 3,
};

const DB_MAJOR_A_BARRE: Chord = Chord {
    name: "Db major (A-shape)",
    shape: "x46664",
    frets: [None, Some(4), Some(6), Some(6), Some(6), Some(4)],
    placements: &[Placement::barre(1, 4, 1, 5), Placement::simple(2, 6, 2), Placement::simple(3, 6, 3), Placement::simple(4, 6, 4)],
    hand_offset: Vec3::new(0.00, 0.00, 0.00),
    barre: true,
    window_fret: 4,
};

const DB_MINOR_A_BARRE: Chord = Chord {
    name: "Db minor (A-shape)",
    shape: "x46654",
    frets: [None, Some(4), Some(6), Some(6), Some(5), Some(4)],
    placements: &[Placement::barre(1, 4, 1, 5), Placement::simple(4, 5, 2), Placement::simple(2, 6, 3), Placement::simple(3, 6, 4)],
    hand_offset: Vec3::new(0.00, 0.00, 0.00),
    barre: true,
    window_fret: 4,
};

const DB_7_A_BARRE: Chord = Chord {
    name: "Db7 (A-shape)",
    shape: "x46464",
    frets: [None, Some(4), Some(6), Some(4), Some(6), Some(4)],
    placements: &[Placement::barre(1, 4, 1, 5), Placement::simple(2, 6, 3), Placement::simple(4, 6, 4)],
    hand_offset: Vec3::new(0.00, 0.00, 0.00),
    barre: true,
    window_fret: 4,
};

const DB_M7_A_BARRE: Chord = Chord {
    name: "Dbm7 (A-shape)",
    shape: "x46454",
    frets: [None, Some(4), Some(6), Some(4), Some(5), Some(4)],
    placements: &[Placement::barre(1, 4, 1, 5), Placement::simple(4, 5, 2), Placement::simple(2, 6, 3)],
    hand_offset: Vec3::new(0.00, 0.00, 0.00),
    barre: true,
    window_fret: 4,
};

const DB_MAJ7_A_BARRE: Chord = Chord {
    name: "Dbmaj7 (A-shape)",
    shape: "x46564",
    frets: [None, Some(4), Some(6), Some(5), Some(6), Some(4)],
    placements: &[Placement::barre(1, 4, 1, 5), Placement::simple(3, 5, 2), Placement::simple(2, 6, 3), Placement::simple(4, 6, 4)],
    hand_offset: Vec3::new(0.00, 0.00, 0.00),
    barre: true,
    window_fret: 4,
};

const D_MAJOR_A_BARRE: Chord = Chord {
    name: "D major (A-shape)",
    shape: "x57775",
    frets: [None, Some(5), Some(7), Some(7), Some(7), Some(5)],
    placements: &[Placement::barre(1, 5, 1, 5), Placement::simple(2, 7, 2), Placement::simple(3, 7, 3), Placement::simple(4, 7, 4)],
    hand_offset: Vec3::new(0.00, 0.00, 0.00),
    barre: true,
    window_fret: 5,
};

const D_MINOR_A_BARRE: Chord = Chord {
    name: "D minor (A-shape)",
    shape: "x57765",
    frets: [None, Some(5), Some(7), Some(7), Some(6), Some(5)],
    placements: &[Placement::barre(1, 5, 1, 5), Placement::simple(4, 6, 2), Placement::simple(2, 7, 3), Placement::simple(3, 7, 4)],
    hand_offset: Vec3::new(0.00, 0.00, 0.00),
    barre: true,
    window_fret: 5,
};

const D_7_A_BARRE: Chord = Chord {
    name: "D7 (A-shape)",
    shape: "x57575",
    frets: [None, Some(5), Some(7), Some(5), Some(7), Some(5)],
    placements: &[Placement::barre(1, 5, 1, 5), Placement::simple(2, 7, 3), Placement::simple(4, 7, 4)],
    hand_offset: Vec3::new(0.00, 0.00, 0.00),
    barre: true,
    window_fret: 5,
};

const D_M7_A_BARRE: Chord = Chord {
    name: "Dm7 (A-shape)",
    shape: "x57565",
    frets: [None, Some(5), Some(7), Some(5), Some(6), Some(5)],
    placements: &[Placement::barre(1, 5, 1, 5), Placement::simple(4, 6, 2), Placement::simple(2, 7, 3)],
    hand_offset: Vec3::new(0.00, 0.00, 0.00),
    barre: true,
    window_fret: 5,
};

const D_MAJ7_A_BARRE: Chord = Chord {
    name: "Dmaj7 (A-shape)",
    shape: "x57675",
    frets: [None, Some(5), Some(7), Some(6), Some(7), Some(5)],
    placements: &[Placement::barre(1, 5, 1, 5), Placement::simple(3, 6, 2), Placement::simple(2, 7, 3), Placement::simple(4, 7, 4)],
    hand_offset: Vec3::new(0.00, 0.00, 0.00),
    barre: true,
    window_fret: 5,
};

const EB_MAJOR_A_BARRE: Chord = Chord {
    name: "Eb major (A-shape)",
    shape: "x68886",
    frets: [None, Some(6), Some(8), Some(8), Some(8), Some(6)],
    placements: &[Placement::barre(1, 6, 1, 5), Placement::simple(2, 8, 2), Placement::simple(3, 8, 3), Placement::simple(4, 8, 4)],
    hand_offset: Vec3::new(0.00, 0.00, 0.00),
    barre: true,
    window_fret: 6,
};

const EB_MINOR_A_BARRE: Chord = Chord {
    name: "Eb minor (A-shape)",
    shape: "x68876",
    frets: [None, Some(6), Some(8), Some(8), Some(7), Some(6)],
    placements: &[Placement::barre(1, 6, 1, 5), Placement::simple(4, 7, 2), Placement::simple(2, 8, 3), Placement::simple(3, 8, 4)],
    hand_offset: Vec3::new(0.00, 0.00, 0.00),
    barre: true,
    window_fret: 6,
};

const EB_7_A_BARRE: Chord = Chord {
    name: "Eb7 (A-shape)",
    shape: "x68686",
    frets: [None, Some(6), Some(8), Some(6), Some(8), Some(6)],
    placements: &[Placement::barre(1, 6, 1, 5), Placement::simple(2, 8, 3), Placement::simple(4, 8, 4)],
    hand_offset: Vec3::new(0.00, 0.00, 0.00),
    barre: true,
    window_fret: 6,
};

const EB_M7_A_BARRE: Chord = Chord {
    name: "Ebm7 (A-shape)",
    shape: "x68676",
    frets: [None, Some(6), Some(8), Some(6), Some(7), Some(6)],
    placements: &[Placement::barre(1, 6, 1, 5), Placement::simple(4, 7, 2), Placement::simple(2, 8, 3)],
    hand_offset: Vec3::new(0.00, 0.00, 0.00),
    barre: true,
    window_fret: 6,
};

const EB_MAJ7_A_BARRE: Chord = Chord {
    name: "Ebmaj7 (A-shape)",
    shape: "x68786",
    frets: [None, Some(6), Some(8), Some(7), Some(8), Some(6)],
    placements: &[Placement::barre(1, 6, 1, 5), Placement::simple(3, 7, 2), Placement::simple(2, 8, 3), Placement::simple(4, 8, 4)],
    hand_offset: Vec3::new(0.00, 0.00, 0.00),
    barre: true,
    window_fret: 6,
};

const E_MAJOR_A_BARRE: Chord = Chord {
    name: "E major (A-shape)",
    shape: "x79997",
    frets: [None, Some(7), Some(9), Some(9), Some(9), Some(7)],
    placements: &[Placement::barre(1, 7, 1, 5), Placement::simple(2, 9, 2), Placement::simple(3, 9, 3), Placement::simple(4, 9, 4)],
    hand_offset: Vec3::new(0.00, 0.00, 0.00),
    barre: true,
    window_fret: 7,
};

const E_MINOR_A_BARRE: Chord = Chord {
    name: "E minor (A-shape)",
    shape: "x79987",
    frets: [None, Some(7), Some(9), Some(9), Some(8), Some(7)],
    placements: &[Placement::barre(1, 7, 1, 5), Placement::simple(4, 8, 2), Placement::simple(2, 9, 3), Placement::simple(3, 9, 4)],
    hand_offset: Vec3::new(0.00, 0.00, 0.00),
    barre: true,
    window_fret: 7,
};

const E_7_A_BARRE: Chord = Chord {
    name: "E7 (A-shape)",
    shape: "x79797",
    frets: [None, Some(7), Some(9), Some(7), Some(9), Some(7)],
    placements: &[Placement::barre(1, 7, 1, 5), Placement::simple(2, 9, 3), Placement::simple(4, 9, 4)],
    hand_offset: Vec3::new(0.00, 0.00, 0.00),
    barre: true,
    window_fret: 7,
};

const E_M7_A_BARRE: Chord = Chord {
    name: "Em7 (A-shape)",
    shape: "x79787",
    frets: [None, Some(7), Some(9), Some(7), Some(8), Some(7)],
    placements: &[Placement::barre(1, 7, 1, 5), Placement::simple(4, 8, 2), Placement::simple(2, 9, 3)],
    hand_offset: Vec3::new(0.00, 0.00, 0.00),
    barre: true,
    window_fret: 7,
};

const E_MAJ7_A_BARRE: Chord = Chord {
    name: "Emaj7 (A-shape)",
    shape: "x79897",
    frets: [None, Some(7), Some(9), Some(8), Some(9), Some(7)],
    placements: &[Placement::barre(1, 7, 1, 5), Placement::simple(3, 8, 2), Placement::simple(2, 9, 3), Placement::simple(4, 9, 4)],
    hand_offset: Vec3::new(0.00, 0.00, 0.00),
    barre: true,
    window_fret: 7,
};

const F_7_E_BARRE: Chord = Chord {
    name: "F7 (E-shape)",
    shape: "131211",
    frets: [Some(1), Some(3), Some(1), Some(2), Some(1), Some(1)],
    placements: &[Placement::barre(0, 1, 1, 5), Placement::simple(1, 3, 2), Placement::simple(3, 2, 3)],
    hand_offset: Vec3::new(-0.35, 0.08, -0.10),
    barre: true,
    window_fret: 1,
};

const F_M7_E_BARRE: Chord = Chord {
    name: "Fm7 (E-shape)",
    shape: "131111",
    frets: [Some(1), Some(3), Some(1), Some(1), Some(1), Some(1)],
    placements: &[Placement::barre(0, 1, 1, 5), Placement::simple(1, 3, 2)],
    hand_offset: Vec3::new(-0.35, 0.08, -0.10),
    barre: true,
    window_fret: 1,
};

const F_MAJ7_E_BARRE: Chord = Chord {
    name: "Fmaj7 (E-shape)",
    shape: "132211",
    frets: [Some(1), Some(3), Some(2), Some(2), Some(1), Some(1)],
    placements: &[Placement::barre(0, 1, 1, 5), Placement::simple(3, 2, 2), Placement::simple(2, 2, 3), Placement::simple(1, 3, 4)],
    hand_offset: Vec3::new(-0.35, 0.08, -0.10),
    barre: true,
    window_fret: 1,
};

const GB_MAJOR_E_BARRE: Chord = Chord {
    name: "Gb major (E-shape)",
    shape: "244322",
    frets: [Some(2), Some(4), Some(4), Some(3), Some(2), Some(2)],
    placements: &[Placement::barre(0, 2, 1, 5), Placement::simple(3, 3, 2), Placement::simple(2, 4, 3), Placement::simple(1, 4, 4)],
    hand_offset: Vec3::new(-0.35, 0.08, -0.10),
    barre: true,
    window_fret: 2,
};

const GB_MINOR_E_BARRE: Chord = Chord {
    name: "Gb minor (E-shape)",
    shape: "244222",
    frets: [Some(2), Some(4), Some(4), Some(2), Some(2), Some(2)],
    placements: &[Placement::barre(0, 2, 1, 5), Placement::simple(1, 4, 2), Placement::simple(2, 4, 3)],
    hand_offset: Vec3::new(-0.35, 0.08, -0.10),
    barre: true,
    window_fret: 2,
};

const GB_7_E_BARRE: Chord = Chord {
    name: "Gb7 (E-shape)",
    shape: "242322",
    frets: [Some(2), Some(4), Some(2), Some(3), Some(2), Some(2)],
    placements: &[Placement::barre(0, 2, 1, 5), Placement::simple(1, 4, 2), Placement::simple(3, 3, 3)],
    hand_offset: Vec3::new(-0.35, 0.08, -0.10),
    barre: true,
    window_fret: 2,
};

const GB_M7_E_BARRE: Chord = Chord {
    name: "Gbm7 (E-shape)",
    shape: "242222",
    frets: [Some(2), Some(4), Some(2), Some(2), Some(2), Some(2)],
    placements: &[Placement::barre(0, 2, 1, 5), Placement::simple(1, 4, 2)],
    hand_offset: Vec3::new(-0.35, 0.08, -0.10),
    barre: true,
    window_fret: 2,
};

const GB_MAJ7_E_BARRE: Chord = Chord {
    name: "Gbmaj7 (E-shape)",
    shape: "243322",
    frets: [Some(2), Some(4), Some(3), Some(3), Some(2), Some(2)],
    placements: &[Placement::barre(0, 2, 1, 5), Placement::simple(3, 3, 2), Placement::simple(2, 3, 3), Placement::simple(1, 4, 4)],
    hand_offset: Vec3::new(-0.35, 0.08, -0.10),
    barre: true,
    window_fret: 2,
};

const G_MAJOR_E_BARRE: Chord = Chord {
    name: "G major (E-shape)",
    shape: "355433",
    frets: [Some(3), Some(5), Some(5), Some(4), Some(3), Some(3)],
    placements: &[Placement::barre(0, 3, 1, 5), Placement::simple(3, 4, 2), Placement::simple(2, 5, 3), Placement::simple(1, 5, 4)],
    hand_offset: Vec3::new(-0.35, 0.08, -0.10),
    barre: true,
    window_fret: 3,
};

const G_MINOR_E_BARRE: Chord = Chord {
    name: "G minor (E-shape)",
    shape: "355333",
    frets: [Some(3), Some(5), Some(5), Some(3), Some(3), Some(3)],
    placements: &[Placement::barre(0, 3, 1, 5), Placement::simple(1, 5, 2), Placement::simple(2, 5, 3)],
    hand_offset: Vec3::new(-0.35, 0.08, -0.10),
    barre: true,
    window_fret: 3,
};

const G_7_E_BARRE: Chord = Chord {
    name: "G7 (E-shape)",
    shape: "353433",
    frets: [Some(3), Some(5), Some(3), Some(4), Some(3), Some(3)],
    placements: &[Placement::barre(0, 3, 1, 5), Placement::simple(1, 5, 2), Placement::simple(3, 4, 3)],
    hand_offset: Vec3::new(-0.35, 0.08, -0.10),
    barre: true,
    window_fret: 3,
};

const G_M7_E_BARRE: Chord = Chord {
    name: "Gm7 (E-shape)",
    shape: "353333",
    frets: [Some(3), Some(5), Some(3), Some(3), Some(3), Some(3)],
    placements: &[Placement::barre(0, 3, 1, 5), Placement::simple(1, 5, 2)],
    hand_offset: Vec3::new(-0.35, 0.08, -0.10),
    barre: true,
    window_fret: 3,
};

const G_MAJ7_E_BARRE: Chord = Chord {
    name: "Gmaj7 (E-shape)",
    shape: "354433",
    frets: [Some(3), Some(5), Some(4), Some(4), Some(3), Some(3)],
    placements: &[Placement::barre(0, 3, 1, 5), Placement::simple(3, 4, 2), Placement::simple(2, 4, 3), Placement::simple(1, 5, 4)],
    hand_offset: Vec3::new(-0.35, 0.08, -0.10),
    barre: true,
    window_fret: 3,
};

const AB_MAJOR_E_BARRE: Chord = Chord {
    name: "Ab major (E-shape)",
    shape: "466544",
    frets: [Some(4), Some(6), Some(6), Some(5), Some(4), Some(4)],
    placements: &[Placement::barre(0, 4, 1, 5), Placement::simple(3, 5, 2), Placement::simple(2, 6, 3), Placement::simple(1, 6, 4)],
    hand_offset: Vec3::new(-0.35, 0.08, -0.10),
    barre: true,
    window_fret: 4,
};

const AB_MINOR_E_BARRE: Chord = Chord {
    name: "Ab minor (E-shape)",
    shape: "466444",
    frets: [Some(4), Some(6), Some(6), Some(4), Some(4), Some(4)],
    placements: &[Placement::barre(0, 4, 1, 5), Placement::simple(1, 6, 2), Placement::simple(2, 6, 3)],
    hand_offset: Vec3::new(-0.35, 0.08, -0.10),
    barre: true,
    window_fret: 4,
};

const AB_7_E_BARRE: Chord = Chord {
    name: "Ab7 (E-shape)",
    shape: "464544",
    frets: [Some(4), Some(6), Some(4), Some(5), Some(4), Some(4)],
    placements: &[Placement::barre(0, 4, 1, 5), Placement::simple(1, 6, 2), Placement::simple(3, 5, 3)],
    hand_offset: Vec3::new(-0.35, 0.08, -0.10),
    barre: true,
    window_fret: 4,
};

const AB_M7_E_BARRE: Chord = Chord {
    name: "Abm7 (E-shape)",
    shape: "464444",
    frets: [Some(4), Some(6), Some(4), Some(4), Some(4), Some(4)],
    placements: &[Placement::barre(0, 4, 1, 5), Placement::simple(1, 6, 2)],
    hand_offset: Vec3::new(-0.35, 0.08, -0.10),
    barre: true,
    window_fret: 4,
};

const AB_MAJ7_E_BARRE: Chord = Chord {
    name: "Abmaj7 (E-shape)",
    shape: "465544",
    frets: [Some(4), Some(6), Some(5), Some(5), Some(4), Some(4)],
    placements: &[Placement::barre(0, 4, 1, 5), Placement::simple(3, 5, 2), Placement::simple(2, 5, 3), Placement::simple(1, 6, 4)],
    hand_offset: Vec3::new(-0.35, 0.08, -0.10),
    barre: true,
    window_fret: 4,
};

const A_MAJOR_E_BARRE: Chord = Chord {
    name: "A major (E-shape)",
    shape: "577655",
    frets: [Some(5), Some(7), Some(7), Some(6), Some(5), Some(5)],
    placements: &[Placement::barre(0, 5, 1, 5), Placement::simple(3, 6, 2), Placement::simple(2, 7, 3), Placement::simple(1, 7, 4)],
    hand_offset: Vec3::new(-0.35, 0.08, -0.10),
    barre: true,
    window_fret: 5,
};

const A_MINOR_E_BARRE: Chord = Chord {
    name: "A minor (E-shape)",
    shape: "577555",
    frets: [Some(5), Some(7), Some(7), Some(5), Some(5), Some(5)],
    placements: &[Placement::barre(0, 5, 1, 5), Placement::simple(1, 7, 2), Placement::simple(2, 7, 3)],
    hand_offset: Vec3::new(-0.35, 0.08, -0.10),
    barre: true,
    window_fret: 5,
};

const A_7_E_BARRE: Chord = Chord {
    name: "A7 (E-shape)",
    shape: "575655",
    frets: [Some(5), Some(7), Some(5), Some(6), Some(5), Some(5)],
    placements: &[Placement::barre(0, 5, 1, 5), Placement::simple(1, 7, 2), Placement::simple(3, 6, 3)],
    hand_offset: Vec3::new(-0.35, 0.08, -0.10),
    barre: true,
    window_fret: 5,
};

const A_M7_E_BARRE: Chord = Chord {
    name: "Am7 (E-shape)",
    shape: "575555",
    frets: [Some(5), Some(7), Some(5), Some(5), Some(5), Some(5)],
    placements: &[Placement::barre(0, 5, 1, 5), Placement::simple(1, 7, 2)],
    hand_offset: Vec3::new(-0.35, 0.08, -0.10),
    barre: true,
    window_fret: 5,
};

const A_MAJ7_E_BARRE: Chord = Chord {
    name: "Amaj7 (E-shape)",
    shape: "576655",
    frets: [Some(5), Some(7), Some(6), Some(6), Some(5), Some(5)],
    placements: &[Placement::barre(0, 5, 1, 5), Placement::simple(3, 6, 2), Placement::simple(2, 6, 3), Placement::simple(1, 7, 4)],
    hand_offset: Vec3::new(-0.35, 0.08, -0.10),
    barre: true,
    window_fret: 5,
};

const B_MAJOR_A_BARRE: Chord = Chord {
    name: "B major (A-shape)",
    shape: "x24442",
    frets: [None, Some(2), Some(4), Some(4), Some(4), Some(2)],
    placements: &[Placement::barre(1, 2, 1, 5), Placement::simple(2, 4, 2), Placement::simple(3, 4, 3), Placement::simple(4, 4, 4)],
    hand_offset: Vec3::new(0.00, 0.00, 0.00),
    barre: true,
    window_fret: 2,
};

const B_MINOR_A_BARRE: Chord = Chord {
    name: "B minor (A-shape)",
    shape: "x24432",
    frets: [None, Some(2), Some(4), Some(4), Some(3), Some(2)],
    placements: &[Placement::barre(1, 2, 1, 5), Placement::simple(4, 3, 2), Placement::simple(2, 4, 3), Placement::simple(3, 4, 4)],
    hand_offset: Vec3::new(0.00, 0.00, 0.00),
    barre: true,
    window_fret: 2,
};

const B_7_A_BARRE: Chord = Chord {
    name: "B7 (A-shape)",
    shape: "x24242",
    frets: [None, Some(2), Some(4), Some(2), Some(4), Some(2)],
    placements: &[Placement::barre(1, 2, 1, 5), Placement::simple(2, 4, 3), Placement::simple(4, 4, 4)],
    hand_offset: Vec3::new(0.00, 0.00, 0.00),
    barre: true,
    window_fret: 2,
};

const B_M7_A_BARRE: Chord = Chord {
    name: "Bm7 (A-shape)",
    shape: "x24232",
    frets: [None, Some(2), Some(4), Some(2), Some(3), Some(2)],
    placements: &[Placement::barre(1, 2, 1, 5), Placement::simple(4, 3, 2), Placement::simple(2, 4, 3)],
    hand_offset: Vec3::new(0.00, 0.00, 0.00),
    barre: true,
    window_fret: 2,
};

const B_MAJ7_A_BARRE: Chord = Chord {
    name: "Bmaj7 (A-shape)",
    shape: "x24342",
    frets: [None, Some(2), Some(4), Some(3), Some(4), Some(2)],
    placements: &[Placement::barre(1, 2, 1, 5), Placement::simple(3, 3, 2), Placement::simple(2, 4, 3), Placement::simple(4, 4, 4)],
    hand_offset: Vec3::new(0.00, 0.00, 0.00),
    barre: true,
    window_fret: 2,
};

pub const BARRE_CHORDS: &[Chord] = &[
    C_MAJOR_A_BARRE,
    C_MINOR_A_BARRE,
    C_7_A_BARRE,
    C_M7_A_BARRE,
    C_MAJ7_A_BARRE,
    DB_MAJOR_A_BARRE,
    DB_MINOR_A_BARRE,
    DB_7_A_BARRE,
    DB_M7_A_BARRE,
    DB_MAJ7_A_BARRE,
    D_MAJOR_A_BARRE,
    D_MINOR_A_BARRE,
    D_7_A_BARRE,
    D_M7_A_BARRE,
    D_MAJ7_A_BARRE,
    EB_MAJOR_A_BARRE,
    EB_MINOR_A_BARRE,
    EB_7_A_BARRE,
    EB_M7_A_BARRE,
    EB_MAJ7_A_BARRE,
    E_MAJOR_A_BARRE,
    E_MINOR_A_BARRE,
    E_7_A_BARRE,
    E_M7_A_BARRE,
    E_MAJ7_A_BARRE,
    F_7_E_BARRE,
    F_M7_E_BARRE,
    F_MAJ7_E_BARRE,
    GB_MAJOR_E_BARRE,
    GB_MINOR_E_BARRE,
    GB_7_E_BARRE,
    GB_M7_E_BARRE,
    GB_MAJ7_E_BARRE,
    G_MAJOR_E_BARRE,
    G_MINOR_E_BARRE,
    G_7_E_BARRE,
    G_M7_E_BARRE,
    G_MAJ7_E_BARRE,
    AB_MAJOR_E_BARRE,
    AB_MINOR_E_BARRE,
    AB_7_E_BARRE,
    AB_M7_E_BARRE,
    AB_MAJ7_E_BARRE,
    A_MAJOR_E_BARRE,
    A_MINOR_E_BARRE,
    A_7_E_BARRE,
    A_M7_E_BARRE,
    A_MAJ7_E_BARRE,
    B_MAJOR_A_BARRE,
    B_MINOR_A_BARRE,
    B_7_A_BARRE,
    B_M7_A_BARRE,
    B_MAJ7_A_BARRE,
];
