//! Chord catalogue: the 17 shapes from the fret-hand page.
//!
//! Each chord is a name, a 6-string shape (low E to high e), the frets used for
//! marker display, and the finger placements the solver poses. `hand_offset` is a
//! whole-hand translation applied to MCPs/palm/wrist/thumb together (zero for the
//! open chords, non-zero for the F barre so the index can lay across the fret).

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
    hand_offset: Vec3::new(-0.35, 0.08, -0.10),
    barre: true,
    placements: &[
        Placement::barre(0, 1, 1, 5),
        Placement::simple(3, 2, 2),
        Placement::simple(2, 3, 3),
        Placement::simple(1, 3, 4),
    ],
};

pub const CHORDS: &[Chord] = &[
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
];
