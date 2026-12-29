//! Chord catalogue: the 17 shapes from the fret-hand page plus 6 barre chords
//! and the generated movable E/A-shape barre chords covering all 12 roots.
//!
//! Each chord is a name, a 6-string shape (low E to high e), the frets used for
//! marker display, and the finger placements the solver poses. `hand_offset` is a
//! whole-hand translation applied to MCPs/palm/wrist/thumb together (zero for the
//! open chords and the A-root barres, non-zero for the E-root F barres so the
//! index can lay across the fret).

#[path = "barre_chords.rs"]
pub mod barre_chords;

use crate::ik::Placement;
use crate::math::Vec3;

/// Fret value per string, low E (index 0) to high e (index 5).
/// `None` = muted (x), `Some(0)` = open, `Some(n)` = fret n.
pub type Frets = [Option<u8>; 6];

#[derive(Clone, Copy, Debug)]
pub struct Chord {
    pub name: &'static str,
    pub shape: &'static str,
    pub frets: Frets,
    pub placements: &'static [Placement],
    /// Whole-hand offset (applied to every MCP/palm/wrist/thumb). Zero for open chords.
    pub hand_offset: Vec3,
    /// Whether this chord uses a barre (drives thumb pose and barre finger arch).
    pub barre: bool,
    /// Absolute fret shown at the left edge of the 5-fret board window (1 = nut).
    pub window_fret: usize,
}

const C_MAJOR: Chord = Chord {
    name: "C major",
    shape: "x32010",
    frets: [None, Some(3), Some(2), Some(0), Some(1), Some(0)],
    placements: &[
        Placement::simple(1, 3, 3),
        Placement::simple(2, 2, 2),
        Placement::simple(4, 1, 1),
    ],
    window_fret: 1,
    hand_offset: Vec3::ZERO,
    barre: false,
};

const G_MAJOR: Chord = Chord {
    name: "G major",
    shape: "320003",
    frets: [Some(3), Some(2), Some(0), Some(0), Some(0), Some(3)],
    placements: &[
        Placement::simple(0, 3, 2),
        Placement::simple(1, 2, 1),
        Placement::simple(5, 3, 3),
    ],
    window_fret: 1,
    hand_offset: Vec3::ZERO,
    barre: false,
};

const D_MAJOR: Chord = Chord {
    name: "D major",
    shape: "xx0232",
    frets: [None, None, Some(0), Some(2), Some(3), Some(2)],
    placements: &[
        Placement::simple(3, 2, 1),
        Placement::simple(4, 3, 3),
        Placement::simple(5, 2, 2),
    ],
    window_fret: 1,
    hand_offset: Vec3::ZERO,
    barre: false,
};

const E_MAJOR: Chord = Chord {
    name: "E major",
    shape: "022100",
    frets: [Some(0), Some(2), Some(2), Some(1), Some(0), Some(0)],
    placements: &[
        Placement::simple(1, 2, 2),
        Placement::simple(2, 2, 3),
        Placement::simple(3, 1, 1),
    ],
    window_fret: 1,
    hand_offset: Vec3::ZERO,
    barre: false,
};

const A_MAJOR: Chord = Chord {
    name: "A major",
    shape: "x02220",
    frets: [None, Some(0), Some(2), Some(2), Some(2), Some(0)],
    placements: &[
        Placement::simple(2, 2, 1),
        Placement::simple(3, 2, 2),
        Placement::simple(4, 2, 3),
    ],
    window_fret: 1,
    hand_offset: Vec3::ZERO,
    barre: false,
};

const A_MINOR: Chord = Chord {
    name: "A minor",
    shape: "x02210",
    frets: [None, Some(0), Some(2), Some(2), Some(1), Some(0)],
    placements: &[
        Placement::simple(2, 2, 2),
        Placement::simple(3, 2, 3),
        Placement::simple(4, 1, 1),
    ],
    window_fret: 1,
    hand_offset: Vec3::ZERO,
    barre: false,
};

const E_MINOR: Chord = Chord {
    name: "E minor",
    shape: "022000",
    frets: [Some(0), Some(2), Some(2), Some(0), Some(0), Some(0)],
    placements: &[
        Placement::simple(1, 2, 2),
        Placement::simple(2, 2, 3),
    ],
    window_fret: 1,
    hand_offset: Vec3::ZERO,
    barre: false,
};

const D_MINOR: Chord = Chord {
    name: "D minor",
    shape: "xx0231",
    frets: [None, None, Some(0), Some(2), Some(3), Some(1)],
    placements: &[
        Placement::simple(3, 2, 2),
        Placement::simple(4, 3, 3),
        Placement::simple(5, 1, 1),
    ],
    window_fret: 1,
    hand_offset: Vec3::ZERO,
    barre: false,
};

// M/R/P variations: each finger shifted up by one (index->middle, middle->ring, ring->pinky).
const C_MAJOR_MRP: Chord = Chord {
    name: "C major (M/R/P variation)",
    shape: "x32010",
    frets: C_MAJOR.frets,
    placements: &[
        Placement::simple(1, 3, 4),
        Placement::simple(2, 2, 3),
        Placement::simple(4, 1, 2),
    ],
    window_fret: 1,
    hand_offset: Vec3::ZERO,
    barre: false,
};

const G_MAJOR_MRP: Chord = Chord {
    name: "G major (M/R/P variation)",
    shape: "320003",
    frets: G_MAJOR.frets,
    placements: &[
        Placement::simple(0, 3, 3),
        Placement::simple(1, 2, 2),
        Placement::simple(5, 3, 4),
    ],
    window_fret: 1,
    hand_offset: Vec3::ZERO,
    barre: false,
};

const D_MAJOR_MRP: Chord = Chord {
    name: "D major (M/R/P variation)",
    shape: "xx0232",
    frets: D_MAJOR.frets,
    placements: &[
        Placement::simple(3, 2, 2),
        Placement::simple(4, 3, 4),
        Placement::simple(5, 2, 3),
    ],
    window_fret: 1,
    hand_offset: Vec3::ZERO,
    barre: false,
};

const E_MAJOR_MRP: Chord = Chord {
    name: "E major (M/R/P variation)",
    shape: "022100",
    frets: E_MAJOR.frets,
    placements: &[
        Placement::simple(1, 2, 3),
        Placement::simple(2, 2, 4),
        Placement::simple(3, 1, 2),
    ],
    window_fret: 1,
    hand_offset: Vec3::ZERO,
    barre: false,
};

const A_MAJOR_MRP: Chord = Chord {
    name: "A major (M/R/P variation)",
    shape: "x02220",
    frets: A_MAJOR.frets,
    placements: &[
        Placement::simple(2, 2, 2),
        Placement::simple(3, 2, 3),
        Placement::simple(4, 2, 4),
    ],
    window_fret: 1,
    hand_offset: Vec3::ZERO,
    barre: false,
};

const A_MINOR_MRP: Chord = Chord {
    name: "A minor (M/R/P variation)",
    shape: "x02210",
    frets: A_MINOR.frets,
    placements: &[
        Placement::simple(2, 2, 3),
        Placement::simple(3, 2, 4),
        Placement::simple(4, 1, 2),
    ],
    window_fret: 1,
    hand_offset: Vec3::ZERO,
    barre: false,
};

const E_MINOR_MRP: Chord = Chord {
    name: "E minor (M/R/P variation)",
    shape: "022000",
    frets: E_MINOR.frets,
    placements: &[
        Placement::simple(1, 2, 3),
        Placement::simple(2, 2, 4),
    ],
    window_fret: 1,
    hand_offset: Vec3::ZERO,
    barre: false,
};

const D_MINOR_MRP: Chord = Chord {
    name: "D minor (M/R/P variation)",
    shape: "xx0231",
    frets: D_MINOR.frets,
    placements: &[
        Placement::simple(3, 2, 3),
        Placement::simple(4, 3, 4),
        Placement::simple(5, 1, 2),
    ],
    window_fret: 1,
    hand_offset: Vec3::ZERO,
    barre: false,
};

const F_MAJOR: Chord = Chord {
    name: "F major",
    shape: "133211",
    frets: [Some(1), Some(3), Some(3), Some(2), Some(1), Some(1)],
    // Whole-hand offset moves MCPs/palm/wrist/thumb together so the index can
    // lay across fret 1 while the other fingers arch onto frets 2-3.
    // Computed for fixed-length fingers: shift left/down so the index reaches
    // the low-E side without stretching.
    window_fret: 1,
    hand_offset: Vec3::new(-0.35, 0.08, -0.10),
    barre: true,
    placements: &[
        Placement::barre(0, 1, 1, 5),
        Placement::simple(3, 2, 2),
        Placement::simple(2, 3, 3),
        Placement::simple(1, 3, 4),
    ],
};

const F_MINOR: Chord = Chord {
    name: "F minor",
    shape: "133111",
    frets: [Some(1), Some(3), Some(3), Some(1), Some(1), Some(1)],
    // Same whole-hand accommodation as F major: the index barres fret 1 across
    // all six strings, middle/ring take C (A3) and F (D3), pinky stays lifted.
    window_fret: 1,
    hand_offset: F_MAJOR.hand_offset,
    barre: true,
    placements: &[
        Placement::barre(0, 1, 1, 5),
        Placement::simple(1, 3, 2),
        Placement::simple(2, 3, 3),
    ],
};

const BB_MAJOR: Chord = Chord {
    name: "Bb major",
    shape: "x13331",
    frets: [None, Some(1), Some(3), Some(3), Some(3), Some(1)],
    // A-root barre: index covers A..high e at fret 1; fixed-length fingers
    // reach frets 2-3 with the hand at its base position.
    window_fret: 1,
    hand_offset: Vec3::ZERO,
    barre: true,
    placements: &[
        Placement::barre(1, 1, 1, 5),
        Placement::simple(2, 3, 2),
        Placement::simple(3, 3, 3),
        Placement::simple(4, 3, 4),
    ],
};

const BB_MINOR: Chord = Chord {
    name: "Bb minor",
    shape: "x13321",
    frets: [None, Some(1), Some(3), Some(3), Some(2), Some(1)],
    window_fret: 1,
    hand_offset: Vec3::ZERO,
    barre: true,
    // A-minor barre shape: index barres, middle presses B string 2nd fret,
    // ring presses D string 3rd, pinky presses G string 3rd.
    placements: &[
        Placement::barre(1, 1, 1, 5),
        Placement::simple(2, 3, 3),
        Placement::simple(3, 3, 4),
        Placement::simple(4, 2, 2),
    ],
};

const BB7: Chord = Chord {
    name: "Bb7",
    shape: "x13131",
    frets: [None, Some(1), Some(3), Some(1), Some(3), Some(1)],
    window_fret: 1,
    hand_offset: Vec3::ZERO,
    barre: true,
    // A-shape dominant 7 barre: index barres, ring on D3, pinky on B3.
    placements: &[
        Placement::barre(1, 1, 1, 5),
        Placement::simple(2, 3, 3),
        Placement::simple(4, 3, 4),
    ],
};

const BBM7: Chord = Chord {
    name: "Bbm7",
    shape: "x13121",
    frets: [None, Some(1), Some(3), Some(1), Some(2), Some(1)],
    window_fret: 1,
    hand_offset: Vec3::ZERO,
    barre: true,
    // A-shape minor 7 barre: index barres, middle on B2, ring on D3.
    placements: &[
        Placement::barre(1, 1, 1, 5),
        Placement::simple(2, 3, 3),
        Placement::simple(4, 2, 2),
    ],
};

const BBMAJ7: Chord = Chord {
    name: "Bbmaj7",
    shape: "x13231",
    frets: [None, Some(1), Some(3), Some(2), Some(3), Some(1)],
    window_fret: 1,
    hand_offset: Vec3::ZERO,
    barre: true,
    // A-shape major 7 barre: index barres, middle on G2, ring on D3, pinky on B3.
    placements: &[
        Placement::barre(1, 1, 1, 5),
        Placement::simple(2, 3, 3),
        Placement::simple(3, 2, 2),
        Placement::simple(4, 3, 4),
    ],
};

const BASE_CHORDS: &[Chord] = &[
    C_MAJOR,
    G_MAJOR,
    D_MAJOR,
    E_MAJOR,
    A_MAJOR,
    A_MINOR,
    E_MINOR,
    D_MINOR,
    C_MAJOR_MRP,
    G_MAJOR_MRP,
    D_MAJOR_MRP,
    E_MAJOR_MRP,
    A_MAJOR_MRP,
    A_MINOR_MRP,
    E_MINOR_MRP,
    D_MINOR_MRP,
    F_MAJOR,
    F_MINOR,
    BB_MAJOR,
    BB_MINOR,
    BB7,
    BBM7,
    BBMAJ7,
];

/// Approved base shapes followed by the generated movable barres; index-aligned
/// with `hand/web/chords.json` and the wasm-bindgen API.
pub const CHORDS: &[Chord] = &{
    let mut all = [BASE_CHORDS[0]; BASE_CHORDS.len() + barre_chords::BARRE_CHORDS.len()];
    let mut i = 0;
    while i < BASE_CHORDS.len() {
        all[i] = BASE_CHORDS[i];
        i += 1;
    }
    let mut j = 0;
    while j < barre_chords::BARRE_CHORDS.len() {
        all[BASE_CHORDS.len() + j] = barre_chords::BARRE_CHORDS[j];
        j += 1;
    }
    all
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn barre_shapes_spell_their_chords() {
        let open_midi = [40, 45, 50, 55, 59, 64]; // E2 A2 D3 G3 B3 E4
        let expected: [(&str, &[i32]); 6] = [
            ("F minor", &[5, 8, 0]),     // F, Ab, C
            ("Bb major", &[10, 2, 5]),   // Bb, D, F
            ("Bb minor", &[10, 1, 5]),   // Bb, Db, F
            ("Bb7", &[10, 2, 5, 8]),     // Bb, D, F, Ab
            ("Bbm7", &[10, 1, 5, 8]),    // Bb, Db, F, Ab
            ("Bbmaj7", &[10, 2, 5, 9]),  // Bb, D, F, A
        ];
        for (name, pcs) in expected {
            let chord = CHORDS.iter().find(|c| c.name == name).unwrap();
            let mut found: Vec<i32> = Vec::new();
            for (s, fret) in chord.frets.iter().enumerate() {
                if let Some(f) = fret {
                    let pc = (open_midi[s] + *f as i32) % 12;
                    if !found.contains(&pc) { found.push(pc); }
                }
            }
            assert_eq!(found.len(), pcs.len(), "{} has {} pitch classes", name, found.len());
            assert!(pcs.iter().all(|pc| found.contains(pc)),
                "{} shape {} spells {:?}, expected {:?}", name, chord.shape, found, pcs);
        }
    }

    #[test]
    fn a_shape_chords_use_the_expected_fingers() {
        let finger_at = |name: &str, string_index: usize, fret: usize| -> usize {
            let chord = CHORDS.iter().find(|c| c.name == name).unwrap();
            chord.placements.iter()
                .find(|p| p.string_index == string_index && p.fret == fret
                    && p.barre_to_string_index.is_none())
                .map(|p| p.finger)
                .unwrap_or(0)
        };
        assert_eq!(finger_at("Bb minor", 4, 2), 2, "Bbm B2 should be middle");
        assert_eq!(finger_at("Bb7", 2, 3), 3, "Bb7 D3 should be ring");
        assert_eq!(finger_at("Bb7", 4, 3), 4, "Bb7 B3 should be pinky");
        assert_eq!(finger_at("Bbm7", 4, 2), 2, "Bbm7 B2 should be middle");
        assert_eq!(finger_at("Bbmaj7", 3, 2), 2, "Bbmaj7 G2 should be middle");
        assert_eq!(finger_at("Bbmaj7", 4, 3), 4, "Bbmaj7 B3 should be pinky");
    }
}
