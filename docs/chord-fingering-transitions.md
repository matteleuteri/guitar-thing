# Chord fingering transition animations

Design notes for a new feature: given a chord progression (and optionally a
tablature/voicing hint), generate an animation of recommended fingering
positions for each chord and the hand movement between them.

This document captures the product shape, the algorithm, and how it fits the
existing codebase. It is a plan, not an implemented feature.

## Goal

Help a guitarist see **how to move** through a progression, not just what each
chord shape is.

For each chord in a progression, the app should:

1. discover playable voicings/fingerings that sound the chord on the chosen
   tuning and string set;
2. pick a sequence of fingerings that is easy to transition through (lowest
   movement/awkwardness across the whole progression, not per-chord in
   isolation);
3. animate the selected finger placements over time so the player can follow
   the change.

The key design choice: **generate valid candidates, then rank transitions**.
There may be several playable fingerings for one chord name, and the easiest
choice depends on what comes before and after.

## Why this fits the codebase

The project already has most of the musical primitives:

- `src/theory.ts` — pitch classes, MIDI names, tunings (`TUNINGS`,
  `parseStringMidi`, `midiName`), chord-name parsing (`parseChord`) and chord
  identification (`chordName`).
- `src/fretboard.ts` — fretboard position search (`findPositions`) and voicing
  enumeration (`findFingerings`). `Fingering` is currently
  `{ frets: (number | null)[] }` (one slot per string, low → high, `null` =
  muted).
- `src/song.ts` — progression planning. `parseProgression` parses a chord
  sheet, `planGuitarSong` builds per-chord candidates and runs a Viterbi/DP
  shortest path (`bestPath`) over them, and `guitarTransition` scores movement
  (per-string fret delta, mute/unmute penalty, hand-position shift, bass-note
  preference). `rankGuitarVoicings` orders candidates by transition cost from a
  previous shape.
- `src/render.ts` — chord diagram rendering. It already computes finger numbers
  by fret rank (`assignFingers`) and detects simple barres (`findBarres`), but
  those helpers are local to rendering and only approximate.
- `src/riff.ts` / `src/riff-main.ts` — a progression + tab model, voicing pins
  (`VoicingPin` = chord name + shape string), and the "choose a voicing" UX.

The animation feature is a new consumer of these pieces, plus a new layer for
explicit finger assignment and transition visualization.

## Design notes (from the product brief)

1. **Represent the instrument.** Store each string's open pitch as a MIDI note
   number, plus its fret range. Example tuning (low → high): D2, G2, C3, F3, A3,
   D4 = MIDI `[38, 43, 48, 53, 57, 62]`.
2. **Represent each chord.** Convert its name to a set of pitch classes (e.g.
   Gmaj7 = G, B, D, F♯). Use `parseChord`/theory helpers; allow explicit note
   sets as a fallback.
3. **Generate candidate voicings.** Enumerate fret choices for the selected
   strings. Keep candidates whose notes belong to the chord and that include
   required chord tones. Allow repeated notes; optionally require all selected
   strings to ring.
4. **Generate possible fingerings.** Assign fingers to fretted notes while
   enforcing physical constraints: one finger may barre multiple strings at the
   same fret, fingers cannot occupy impossible positions, and the hand's fret
   span stays within a configurable limit. Treat rules as useful approximations,
   not a definitive playability test.
5. **Rank chord sequences.** Cost transitions by hand movement, fret-span
   changes, fingers that must lift/shift, and fingers that can stay planted.
   Penalize large stretches and awkward barre changes. Choose the lowest-cost
   path through the candidate voicings.

Cost model (conceptual):

```text
total cost = sum(transition costs) + sum(awkward-shape penalties)
```

For a first version, use **beam search**: keep only the best few partial
sequences at each chord. This is simpler than a globally perfect search over
large candidate sets and works well with many voicings.

Animation should output each selected fingering as a timestamped state
(fretted string, fret, finger, optional barre) and interpolate finger positions
between states. The motion is a **suggested path**, not a literal prediction of
how every player moves.

## Current MVP (debug)

`debug/fret-hand.html` is a standalone 3D prototype (Three.js, served over HTTP;
no build step) that renders a fretboard and a procedural yellow hand for a single
selected chord.

- Chords: 8 open chords (C, G, D, E, A, Am, Em, Dm) plus an M/R/P variation for
  each (index→middle, middle→ring, ring→pinky), 16 entries total, with Prev/Next
  and arrow-key navigation.
- Data: each chord is explicit (`shape`, per-string `frets`, and `placements`
  with `stringIndex`/`fret`/`finger`). Finger poses are generated heuristically
  (`poseFinger`/`curledFinger`); finger segments are named groups for future
  animation.
- **Pose invariant — a finger bends in ONE plane (Dec 2026).** MCP, PIP, DIP
  and tip interpolate linearly from MCP to tip in XZ (fractions 0.42 and 0.76);
  only Y arches up over the fretboard. Unused fingers use the same planar
  construction along a short lifted, pulled-back direction (`curledFinger`).
  `separateFingerPoses` translates an unused finger WHOLE in Z (capped ±0.18)
  to clear a fretted neighbor; fretted fingers are never shifted or bent
  sideways. Every finger in all 16 chords now has 0° lateral kink at PIP/DIP.
- **Why:** four user-reported "finger bending left/right" bugs (Em M/R/P ring
  and pinky, D minor M/R/P pinky, plus unused pinkies on D/G/C major) all came
  from two sources: `poseFinger` computing PIP's X and Z on *different*
  interpolations (measured 83–94° sideways kinks at PIP in the XZ plane), and
  `separateFingerPoses` nudging individual PIP/DIP joints in X/Z to break
  interpenetration. Clamping the PIP X overshoot did not help because the XZ
  shear remained — the fix had to be planarity by construction.
- Limits: not driven by `findFingerings`/`assignFingers` yet; no transition
  animation; poses are approximate and may need per-shape tuning. Visual
  verification is user-driven (no browser/Playwright in the dev environment).

Next step: extract `assignFingers`/`findBarres` from `src/render.ts` into shared
code and drive the view from computed voicing + fingering data, then animate
transitions between states.

## Proposed model

### Instrument

Reuse the existing tuning model:

```ts
interface InstrumentConfig {
  tuning: number[];      // MIDI per string, index 0 = lowest/thickest
  maxFret: number;       // e.g. 24
  stringCount: number;   // derived from tuning.length
  // optional: which strings the player wants to use / must ring
  allowedStrings?: number[];
}
```

The custom-tuning example from the brief maps directly to the existing format:
`D2 G2 C3 F3 A3 D4` → `[38, 43, 48, 53, 57, 62]` (parseable with the existing
tuning/string-MIDI helpers).

### Voicing vs. fingering

Keep these separate:

- **Voicing** (what sounds): per-string fret/mute choice. This already exists as
  `Fingering { frets: (number | null)[] }` in `fretboard.ts`.
- **Finger assignment** (how to hold it): which finger presses which note/barre.
  This is missing as a first-class model.

Proposed addition:

```ts
type Finger = 1 | 2 | 3 | 4; // index=1, middle=2, ring=3, pinky=4; thumb later/out of scope

interface FingerPlacement {
  stringIndex: number;
  fret: number;          // > 0
  finger: Finger;
}

interface Barre {
  finger: Finger;
  fret: number;
  fromString: number;    // low end of barre (inclusive)
  toString: number;      // high end of barre (inclusive)
}

interface AssignedFingering {
  voicing: (number | null)[];   // same shape as today
  placements: FingerPlacement[];
  barres: Barre[];
  // diagnostics used by ranking / UI
  span: number;                 // max fret - min fret among fretted notes
  minFret: number;
  maxFret: number;
  cost: number;                 // shape awkwardness (static)
}
```

This makes the animation state explicit: every moving element has a finger
identity.

## Candidate generation (voicings)

Reuse `findFingerings` as the first source of voicings. It already enforces:

- every sounding string plays a chord note;
- every chord note is sounded at least once (full coverage);
- minimum 2 sounding strings;
- all sounded frets fit within a `span`-fret window;
- muted strings allowed.

Needed extensions for this feature:

- **String subset / required strings.** Allow constraining which strings may be
  used or must ring (the brief: "chosen string set"). This can be a filter over
  `findFingerings` output first; later fold into generation for performance.
- **Required chord tones.** Today coverage means "every provided pitch class
  sounds". For some chords users may want to require root/3rd/7th but allow
  omitting the 5th. Make "required tones" configurable; default remains full
  coverage to preserve current behavior.
- **Cap/ordering awareness.** `findFingerings` is capped and not musically
  ranked; `planGuitarSong` compensates with DP selection. For animation, prefer
  `rankGuitarVoicings` / DP candidate sets (already ordered by movement cost)
  rather than raw enumeration order.
- **Fret range / position window.** Expose `maxFrets` and `span` in the new UI
  (they already exist).

## Finger assignment

This is the main missing piece. `render.ts` currently assigns fingers by
sorting distinct fretted fret numbers and numbering them 1..N, then detects
contiguous same-fret runs as barres. That is good enough for a static diagram
but not for animation or for legality checks.

### First-pass assignment rules (approximations)

Given a voicing's fretted notes (string, fret), produce one or more plausible
`AssignedFingering`s:

1. **Open/muted strings need no finger.**
2. **Single-fret groups:** notes on the same fret may be a barre (one finger)
   or individual fingers only when physically sensible; prefer a barre when a
   lower fret blocks higher strings.
3. **Ordering constraint:** higher-numbered fingers generally take higher frets,
   and lower-numbered fingers take lower frets / lower strings, but allow small
   crossings only as penalized exceptions (not in v1).
4. **One finger per (string, fret) contact point** except a barre finger, which
   covers one fret across a contiguous/usable string range.
5. **Span limit:** `maxFret - minFret` for non-barre fingers must be within a
   configurable hand span (default small, e.g. 3-4 frets; barre fret counts as
   the anchor).
6. **Barre feasibility:** a barre is plausible when multiple notes share the
   lowest (or a lower) fret and the finger can plausibly lie across them.
   Model as approximation; do not claim anatomical certainty.
7. **Finger count:** at most 4 fingers. A shape requiring more is invalid.

### Scoring a static shape (awkwardness)

Add a shape penalty so the sequence optimizer can avoid "legal but ugly"
grips:

- fret span penalty (wider = worse);
- high-position penalty (optional, small);
- barre penalty (barres cost more than open shapes), extra for high barres;
- muted-string penalty / missing-string penalty depending on user preference;
- stretch penalty when adjacent fingers cover distant frets;
- bonus for open strings / common anchor shapes (small).

This becomes the `+ sum of awkward-shape penalties` term.

### Implementation note

Extract the current `assignFingers` / `findBarres` logic from `src/render.ts`
into a shared module (e.g. `src/fingering.ts`) so rendering, ranking, and
animation use one definition. Keep `render.ts` as a consumer.

## Transition cost

`src/song.ts` already has `guitarTransition` (fret delta + mute change +
hand-position shift) and uses it in a DP. That is a good baseline but it does
not know finger identity.

For animation-quality transitions, extend the cost with finger-aware terms:

- **Anchor/stay bonus (negative cost):** if the same finger keeps the same
  (string, fret), cost near zero; this is the "finger stays planted" case.
- **Finger lift cost:** finger leaves a note.
- **Finger shift cost:** same finger moves fret/string (distance-based).
- **Barre change cost:** barre added/removed/shifted costs more than a small
  single-finger move.
- **Hand-position jump:** keep the existing min-fret-position delta.
- **Mute/string change:** keep the existing mute-change penalty.
- **Stretch penalty:** penalize resulting shape span.

Conceptual total:

```text
pathCost = Σ shapeCost(chord_i, fingering_i)
         + Σ transitionCost(fingering_i, fingering_{i+1})
```

The existing `bestPath` DP is the right primitive when the transition cost
depends only on adjacent chords (Markov property). Beam search is an acceptable
first version when candidate counts are large or when we later add
lookahead/heuristics that are awkward to express as pure DP.

Recommendation:

- v1: keep DP (`bestPath`) over top-N voicing+assignment candidates per chord,
  using an improved transition cost. It is already in the codebase and gives a
  global optimum for the chosen candidate set.
- v2: add beam search as an alternative when exploring larger assignment spaces
  or non-local heuristics.

## Sequence search

Input: ordered chords `[c1..cn]` (from `parseProgression` or tab chord stream).

For each chord:

1. parse to pitch classes (`parseChord`);
2. generate voicing candidates (`findFingerings` / `rankGuitarVoicings` set);
3. generate one or more finger assignments per voicing;
4. score static awkwardness.

Then solve:

- states = assigned-fingering candidates per chord index;
- edge cost = transitionCost(prev, next);
- node cost = shapeCost(next) (+ bass/ preference penalties as today).

Return the best path, and optionally the next K best paths for the UI.

Practical guardrails (already familiar in this repo): cap candidates per chord
(`SONG_CAP`-style budget), surface `truncated`/approximation warnings, and keep
the search deterministic for the same input.

## Animation model

The renderer should consume a timeline, not raw chord names:

```ts
interface FingeringState {
  timeMs: number;
  chordName: string;
  voicing: (number | null)[];
  placements: FingerPlacement[];
  barres: Barre[];
}

interface TransitionPlan {
  states: FingeringState[];
  totalCost: number;
  warnings: string[];
}
```

Rendering approach:

- Draw a fretboard/neck diagram (SVG or DOM grid) with 6 strings and N frets.
- Render each active finger as a labeled marker (`1`-`4`) positioned at
  (string, fret); render a barre as a bar across its string range.
- For a transition, interpolate marker positions between states over a duration.
  Use eased motion and a clear "lift/move/place" phase when a finger changes
  string/fret; fingers that stay planted should not move.
- Show the motion as a **suggested path** (e.g. a faint arc/ghost), not a claim
  about real hand biomechanics.
- Controls: play/pause, step previous/next chord, tempo/speed, loop, scrub.

Animation is visualization only; it must not affect audio scheduling. (The
existing audio path stays in `audio.ts` / transport; any playback of the
progression should reuse it, not duplicate it.)

## UI / page shape

Make it a **new page** (consistent with the project's "busy finder/riff pages,
separate page per tool" pattern): e.g. `transitions.html` + `src/transitions-main.ts`.

Inputs:

- tuning selector + custom tuning (reuse `TUNINGS` / `parseStringMidi`);
- fret range / span / max fret;
- string set to use (default all 6);
- chord progression input (reuse `parseProgression` syntax: `C G Am F`, bars/spaces);
- optional voicing/tab constraints (future: pin a chord shape like riff pins);
- "require all selected strings to ring" / "allow muted strings" toggle.

Outputs:

- ranked sequence suggestions (best / alternatives);
- per-chord diagram with finger numbers;
- transition summary (what moved, what stayed planted);
- animation player.

Keep page wiring thin (like `riff-main.ts`): parse input → plan sequence →
render.

## Phased implementation plan

1. **Model + tests (no UI).**
   - Extract finger assignment into `src/fingering.ts` with unit tests.
   - Add `AssignedFingering`/`TransitionPlan` types.
   - Add finger-aware transition cost and a sequence planner (DP over assigned
     candidates) with deterministic tests.

2. **Planner API.**
   - `planFingeringSequence(progression, instrumentConfig, options)` returning
     best path + alternatives + warnings.
   - Reuse `parseProgression` / `parseChord` / `findFingerings`.

3. **Static rendering.**
   - New page that prints the chosen fingering per chord and highlights held
     fingers between adjacent chords (no animation yet).

4. **Animation.**
   - Timeline/state model + SVG/DOM fretboard animation with step/play controls.

5. **Polish / integration.**
   - Optional: accept a riff chord stream / pinned voicings as input.
   - Optional: click-to-hear each chord (reuse `playVoicing`).
   - Optional: export/share the planned sequence.

## Risks and limits

- **Playability is approximate.** Finger assignment rules are heuristics; some
  "legal" shapes are uncomfortable and some real-player shapes will be rejected.
  Surface this in UI copy.
- **Finger identity is ambiguous.** The same voicing can be fingered multiple
  ways; the planner should consider a few assignments, not one.
- **Combinatorics.** Voicing candidates × assignments × chords can explode; cap
  per chord, beam/DP over capped sets, and show `truncated` when capped.
- **Current transition cost is fret-only.** `guitarTransition` measures fret
  deltas/mutes, not which finger moved. The animation feature needs the
  finger-aware layer; until then, "held finger" is only an approximation.
- **Barres are simplified.** `findBarres` detects contiguous same-fret runs;
  real partial barres and thumb-over are out of scope for v1.
- **Non-standard tunings / string counts.** The model should accept any tuning
  array (the code already does), but the first UI can assume 6 strings.
- **Not a literal hand-motion predictor.** The animation shows suggested
  positions/paths between known states; it does not model hand anatomy or
  individual technique.

## Concrete example

Tuning (low → high): D2 G2 C3 F3 A3 D4 (`[38, 43, 48, 53, 57, 62]`).

Progression: `Gmaj7 C9 Dsus4` (example).

For each chord:

- `parseChord` → pitch classes (`Gmaj7` = G, B, D, F♯).
- `findFingerings` generates voicings in span/window on that tuning.
- finger assignment produces explicit finger/barre placements.
- DP/beam picks the sequence minimizing movement + shape cost.
- UI animates state 1 → state 2 → state 3, keeping planted fingers fixed.

## Definition of done (v1)

- A new page accepts tuning + progression and shows a recommended fingering per
  chord.
- Each fingering has explicit finger numbers/barre markers.
- Adjacent chords show transition cost / held fingers.
- The user can step/play an animation of the fingering changes.
- `npm run build` and `npm test` pass; new logic is covered by node tests
  (assignment legality, transition cost, sequence selection).
