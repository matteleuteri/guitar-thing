# Finger skeleton model

Documentation for the procedural hand engine behind `fret-hand.html`:
`hand/crates/hand-core` (pure Rust) + `hand/crates/hand-web` (wasm-bindgen) +
`hand/web/viewer.js` (WebGL2). The goal is to stop fingers from changing length
between chords while keeping the approved open-chord poses recognizable.

## Problem (the original Three.js page)

The pushed `fret-hand.html` placed PIP/DIP by interpolating from MCP to the fret
target:

- `pip = mcp + (target - mcp) * 0.42`
- `dip = mcp + (target - mcp) * 0.76`
- `tip = target`

Only Y is arched; XZ is linear. That keeps a finger in one plane (good: no
sideways bend), but it makes each bone segment scale with the MCP-to-target
distance. Real finger bones do not scale.

Measured from the original open-chord data (MCP -> target, with the Y arch):

| Finger | min total | median total | max total | example spread |
|---|---:|---:|---:|---|
| 1 index  | 2.01 | 2.44 | 2.77 | C/Am 2.01, D 2.77 |
| 2 middle | 2.53 | 3.33 | 5.60 | D 2.54, G 5.60 |
| 3 ring   | 2.38 | 3.06 | 4.35 | Am 2.38, C 4.35 |
| 4 pinky  | (barre only in current data) | - | - | needs calibration |

The same finger changed length by ~40-120% across open chords — anatomically
wrong and obvious on barres and wide stretches, where the "finger" reads as
rubber. The original `curledFinger` used the same scaling (its three segments
totaled ~1.64 for the index), which is why the fixed-bone engine cannot copy its
coordinates verbatim.

## Anatomy constraints (literature)

Sources (structure / naming):

- Wikipedia, *Phalanx bone* — https://en.wikipedia.org/wiki/Phalanx_bone
- Wikipedia, *Finger* — https://en.wikipedia.org/wiki/Finger

Relevant facts:

1. **Fixed bone segments.** Each non-thumb finger has three phalanges:
   proximal, middle (intermediate), distal. The thumb has a metacarpal plus
   proximal and distal segments. Bone lengths are fixed; pose changes come from
   joint rotation.
2. **Joint types / degrees of freedom.**
   - MCP (metacarpophalangeal, knuckle): condyloid joint, flexion/extension
     plus abduction/adduction (and small passive rotation). This is the main
     "aim" joint.
   - PIP (proximal interphalangeal): hinge, primarily flexion/extension.
   - DIP (distal interphalangeal): hinge, primarily flexion/extension.
   For a guitar-fretting MVP, modeling MCP + PIP + DIP as flexion/extension in
   one plane is a reasonable simplification; sideways reach/spread comes from
   aiming the whole finger, not bending the hinges sideways.
3. **Segment proportion.** Proximal > middle > distal for fingers 2-5, using
   ~45:33:22 proportions normalized to this hand's stylized visual scale.
4. **No lateral finger bend.** PIP/DIP are hinge joints; visible sideways bend
   is a posing bug (this was a real bug in earlier iterations).

## Implemented model

### Fixed lengths (`skeleton.rs`)

`FINGER_LENGTHS` gives [proximal, middle, distal] per finger (1..=4),
calibrated to the median total chain length the approved open chords used:

| Finger | segments | total |
|---|---|---:|
| 1 index  | 1.18, 0.86, 0.57 | 2.61 |
| 2 middle | 1.30, 0.96, 0.64 | 2.90 |
| 3 ring   | 1.26, 0.92, 0.62 | 2.80 |
| 4 pinky  | 1.08, 0.79, 0.53 | 2.40 |

These are `const` and are never scaled by posing. `THUMB_LENGTHS` =
`[0.97596106, 1.12249722, 0.73484692]`, measured from the approved pushed
open-thumb joints `CMC(0.30,-1.10,1.45) -> (-0.65,-0.90,1.35) ->
(-1.65,-0.40,1.45) -> (-1.45,0.10,1.95)`. `THUMB_RADII` and `THUMB_CMC` come
from the same source.

### Planar IK (`ik.rs`)

`solve_finger(mcp, target, lengths, arch)` aims the finger in the vertical plane
through `mcp` and `target` (horizontal direction `dir` in XZ, Y is arch/curl):

1. Sweep MCP flexion angles `a0` around the straight-line base angle plus an
   arch bias (`lerp(0.25, 1.05, arch)`).
2. For each `a0`, place PIP at fixed `l1`, then solve the remaining 2-link chain
   (`l2`, `l3`) analytically, elbow-up so the finger arches over the fretboard.
3. Pick the minimum-cost solution with anatomical hinge penalties (PIP flexion
   ≤ ~1.85 rad, DIP flexion ≤ ~1.35 rad, no hyperextension).

`finger_pose_is_planar` asserts every PIP/DIP lies in that vertical plane for all
76 chords; `all_chords_have_fixed_segment_lengths` asserts every segment equals
its `FINGER_LENGTHS` / `THUMB_LENGTHS` entry.

### Whole-hand accommodation

When a target is out of reach, `solve_hand_offset` moves the entire hand (all
MCPs, palm, wrist and thumb together) until every used finger is within 96% of
its total length. Open chords need no offset (asserted by
`open_chords_need_no_auto_hand_offset`), so their silhouettes match the approved
shapes. The low-E-rooted F major / F minor barres carry an explicit
`hand_offset: (-0.35, 0.08, -0.10)` so the index can barre fret 1 with
fixed-length fingers; the A-rooted Bb major / Bb minor barres need no offset.

### Unused fingers and thumb

- `unused_finger_pose` stands almost vertically alongside the hand, echoing the
  approved pushed silhouette (`angles = [1.57, 1.52, 1.35]`, dir
  `(-sin 0.7, 0, -cos 0.7).normalize()`). Its vertical plane is edge-on to the
  default camera azimuth, so it has no screen-left or screen-right lean; `dir`
  points toward the palm (-X, -Z) and the slightly decreasing angles give only
  a tiny inward tip bend. No segment reverses its horizontal projection
  (which reads as a sideways kink). `separate_unused` translates an unused
  finger **whole in Z** (max ±0.12 *in total* across all relaxation passes) to
  clear a fretted neighbor, preserving planarity, bone lengths and a consistent
  base position across chords.
- `ThumbPose` is non-planar by design: three fixed 3D unit direction vectors
  (`dirs`) applied to `THUMB_LENGTHS`. `open_thumb_pose` uses the normalized
  differences of the approved pushed joints, so at zero hand offset it
  reproduces those joints exactly (asserted by
  `open_thumb_matches_approved_pushed_joints`). `barre_thumb_pose(fret)` solves
  a fixed-length wrap from the CMC to a contact point on the back of the neck
  at the barred fret, so the thumb clamps behind the neck (counter-pressure for
  the barre) instead of resting along the side as in open chords.

### Barre handling

Barre chords use a different wrist/hand position than open chords: the index
barres while the thumb presses the back of the neck. The code models this with
`barre: true` (thumb-behind-neck pose + lowered wrist mesh) and a per-chord
`hand_offset`. The barre index solves with `arch = 0.15` and a target at the
bass end of the barre (`pose_hand`), so it lies mostly straight/flat across the
fret while the other fingers arch onto frets 2-3. Bone lengths stay fixed.
`barre_shapes_spell_their_chords` checks Fm (`133111`), Bb (`x13331`), Bbm
(`x13321`), Bb7 (`x13131`), Bbm7 (`x13121`) and Bbmaj7 (`x13231`) against
their pitch classes.

### Movable barres (5-fret window)

The 23 approved shapes are extended by 53 movable E-shape / A-shape barres that
cover all 12 roots × 5 core qualities (major, minor, 7, m7, maj7) — 60/60
coverage, one barre per combination. `window_fret` is the **absolute** fret
shown at the left edge of the 5-fret board (1 = nut); frets in the data stay
absolute while `fret_z_in` / `fret_line_z_in` / `barre_thumb_pose` use the
relative fret, so the hand pose and camera framing are identical at every
position on the neck. `build_fretboard` extends the neck back to the **real**
nut (`nut_z_in`) with a procedural headstock + six tuning pegs (headstock
length 4.055, pegs at 0.845/2.092/3.339 from the nut, strings reaching 3.113
back — proportions applied from the user's Blender edit of the GLB), real fret
wires down to fret 1; `build_labels` prints up to
three head-side absolute fret numbers before the window. At higher frets the
nut/headstock itself is off-screen, but several frets leading toward the head
stay in frame so the neck's orientation is always readable. Fret-1 copies that reproduce an approved base shape
(F, Fm, Bb, Bbm, Bb7, Bbm7, Bbmaj7) are skipped rather than offered twice in
the picker. Both the JSON catalog and the Rust consts in
`hand/crates/hand-core/src/barre_chords.rs` are generated by
`node scripts/gen-hand-chords.mjs`; `fret-hand.html` states the chord count and
`scripts/smoke.mjs` asserts the coverage, spelling, window labels and WASM
alignment.

## Saved chord shapes (`hand/web/chords.json`)

The 76 shapes are saved in `guitar-thing-hand-chord-v1` as JSON, index-aligned
with the Rust `CHORDS` catalogue and the WASM API. Each chord entry carries:

- `index`, `id`, `name`, `root`, `quality`, `variant` — identity + picker keys
  (`variant`: `standard`, `mrp`, `e-barre` or `a-barre`).
- `shape` (low-E-first `x`/digit string) and `frets` (6 entries, low E → high e;
  `null` = muted, `0` = open).
- `window_fret` — absolute fret at the left edge of the 5-fret board window
  (`1` for the original shapes).
- `barre`, `handOffset` (`[x,y,z]`) — whole-hand accommodation pose.
- `placements` — one entry per fretted finger or barre:
  `{ finger: 1..4, string: 0..5, fret, barreTo?: stringIndex }`.

That decomposition is deliberate so future work can interpolate between shapes:
finger placements, hand offsets and barre flags are explicit data rather than
baked vertices, and finger/string/fret indices match the solver directly.
`scripts/smoke.mjs` checks every entry's name, shape, frets, placements,
window labels and barre flag against the shipped WASM so the JSON cannot
silently drift from the engine that renders it.

`fret-hand.html` uses `hand/web/viewer.js` to load this catalog and present a
Root / Quality / Fingering button picker (arrow keys still cycle the catalog).

## Why earlier attempts regressed

1. **Changing every open chord at once.** New lengths and a new solver replaced
   the known-good proportional pose globally; calibrating from the median and
   keeping zero offset for open chords fixed the silhouettes.
2. **Solving unused fingers through a rest target.** The IK produced an awkward
   downward hook; the fix is a deterministic lifted curl that flexes toward the
   palm plus bounded whole-finger Z clearance.
3. **Auto hand offset on open chords.** That moved MCP bases where no shift was
   needed; now offsets are zero for open chords and explicit for F.

## Out of scope

- Full anatomical hand rig (skinned mesh, ligaments, muscle deformation).
- Collision simulation between fingers/neck.
- Per-user hand size calibration.
