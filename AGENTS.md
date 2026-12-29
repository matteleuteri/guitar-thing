# AGENTS.md — Guide for AI coding tools

Instructions for working in this repo. Read this before editing so you keep behavior
consistent with what the user already approved.

## No pushes without explicit consent

Do **not** run `git push` (or `git commit` without being asked either) — only if
the user explicitly says to. Commit and push exactly when instructed, and tell
them before doing it if they haven't just said so.

## What this project is

A dependency-free browser app ("Note/Chord Finder") with two instrument modes:

1. Takes a set of notes (pitch classes) and an instrument (guitar or piano).
2. **Guitar** — highlights every fretboard position of those notes on a color-coded
   grid (frets 1..N only — open-string dots are intentionally omitted), then lists
   **one** chord — the full set of provided notes — and every voicing of it where all
   muted-string rules hold and all fretted positions sit within a configurable fret
   span (default 5).
3. **Piano** — the linear analogue: a keyboard over a MIDI range with every occurrence
   of each note marked, plus every voicing within a configurable reach in semitones
   (default 12, an octave reach with two hands = up to 10 keys).
4. Lets you play each voicing via Web Audio pluck synthesis.

## Current status (break point — read first)

**The product goal changed (Sep 2026): the app is now a riff/practice
trainer.** The user already likes the pushed app and the debug tools, but what
they actually want is to *tell the app what notes/chords to play, at what
frequencies, and hear how a guitar riff sounds before learning it by hand* —
including chords, sequential (not block) strumming, and a controllable speed.
So the active work is **sequencing/notation**, not sound quality. The user asked
for the uncommitted SF2 work to be re-evaluated rather than built on; verdict:
it is parked (it fixes sample *source*, not the thing that was actually
blocking). Everything on `main` stays as-is.

**The riff trainer is landed on `main` and deployed** (commits `57a9b28` +
`28cdfcf`, pushed to `origin/main`). A "Chord stream + tab lane" notation the
user chose; see "Riff trainer" below for the full design. The full slice:
`src/riff.ts` (model + parser), `src/transport.ts` (lookahead scheduler),
`when`/`strumMs`/`releaseMs` options on `playVoicing`, kit note release in
`src/synth/smplr.ts`, a timeline in `src/render.ts`, and the Riff mode UI. Two
hardening passes followed: the playhead got its own anchor, separate from the
scheduling anchor (sharing one dragged the playhead a lookahead early, so it
clamped at the left edge while the last chord still rang), and the timeline's
geometry moved into `src/timeline.ts` as pure functions of beats. The parser,
transport and geometry have Node unit tests in `tests/`, wired into `npm test`.
The loop-to-bar input defaults to 4 so the shipped 4-bar example loops in full.
The user verified the live page looks right (it was a browser cache issue).
**Not yet done:** any real-browser
listen-through, notation for rhythm/duration, raw Hz/MIDI input, or
finger-number/learning aids.

**Landed since the last breakpoint (Sep 27 2026):**
- **Metronome + count-in** for riff mode: `TransportOptions` (`metronome`,
  `countInBars`) on the transport, `playClick(when, isDownbeat)` in `audio.ts`
  (gain 0.08), Metronome checkbox + Count-in (bars) inputs on the riff page.
- ~~**Visual tab editor** (`src/tab-editor.ts`)~~: a clickable grid (one row per
  string, one column per step) replaces the character-column tab lanes in the
  notation box. Click cycles frets 1-12, right-click clears. The grid is the
  source of truth for tab content and regenerates lane text on every change.
  **Removed Oct 2 2026** — redundant with track drag-and-drop.
- **Tab overlay** (`src/tab-overlay.ts`): the chord/tab overlay logic extracted
  from `riff-main.ts` so it is testable without a browser. Chord notes land on
  their own string rows at the bar line; tab notes override them on the same
  string. 8 tests in `tests/tab-overlay.test.mjs`.
- **Timeline note placement fixed**: each note chip now goes on its own
  string's row in `renderRiffTimeline`, so chord notes spread across strings
  instead of stacking vertically on one row.
- **Combined shape + notes** in "What you'll hear": tab notes override the
  auto-voiced chord on any string they specify, so the readout no longer
  contradicts itself.
- **Chord finder refinements**: playability ranking (muted strings, barre
  detection, open-string bonus, position), top-6 default with a "show all"
  toggle, and a min/max strings-used filter (default 4-6) with live updates.
- **Chord diagram head alignment**: the x/o markers now align with the string
  cells below (added a spacer matching the fret-number column).
- **Progression input two-way sync**: the chord progression input reflects
  whatever chord line is in the notation, so it is a live view of the chord
  stream (not just a one-way write).

**Landed on `main` Oct 2 2026 (commit `1374888`) — the track view, now
DAW-style regions.** The riff page's top section is ONE track (`src/track.ts`,
`renderTrack`): a bar ruler, one chord lane (chord name + auto-voiced
shape), six string lanes (tab notes, with step
gridlines), and the loop region + playhead overlaid — every horizontal
position a fraction of one `.track-canvas`, from `src/timeline.ts`. (The
string names moved into a sticky left gutter, `.track-gutter`, on Oct 3;
no position is a px, regions included.) Every
event is a REGION: left edge exactly at its start beat, width exactly its
span, so the playhead touches a region's left edge the moment it sounds.
The model has no explicit durations, so a region runs to the next event OF
THE SAME KIND (`regionEnds`, tested in `tests/track.test.mjs`): a chord
rings until the next chord (the harmonic rhythm), a tab note until the next
tab note (a string rings through rests), the last of each kind to the piece
end.

**Why regions — three iterations, two user-reported misalignments.** (1)
The event blocks and the per-string grid lived in SEPARATE positioning
contexts, so a block at beat N and its chips drifted apart → unified into
one canvas. (2) The unified blocks were CENTERED on their beats
(`translate(-50%)`), but the eye reads a timeline thing as starting at its
LEFT edge — the user measured the result by eye as "off by a half beat",
and the maths agreed: a ~4rem block's left edge sits ~2rem early, exactly
one eighth-note column. Left-anchored regions kill that reading by
construction, and as a bonus they show duration (a bar-long chord visibly
spans its bar).

What the redesign fixed along the way: the chip rows that overflowed the
12rem canvas (lanes are flow rows now — no fixed height), the missing
string lanes/letters/gridlines (back, as `.track-lane`), and the edge-block
clipping (regions don't overhang, so nothing clips). One alignment trap the
user caught by eye AFTER the regions landed: the 4rem container padding
that had un-clipped the old centered blocks now sat between the scrollbar
and the canvas, and the two read as misaligned — so `.track` carries NO
padding (every position is a fraction of the canvas; padding would
stretch the beat fractions across it).
The playhead is centered on its beat (`translateX(-50%)`) so it straddles
the exact position and stays half-visible at the flush canvas edges.

**Lead-in beat (Oct 1, user's request — REMOVED Oct 3 2026):** the track
used to open one beat before the music and Play swept the empty beat in
silence/click. The user didn't want it, so `LEAD_IN_BEATS` is `0` and the
transport's `leadInBeats` option is dormant (default 0, still exercised by
`tests/transport.test.mjs`). The geometry plumbing for lead-in remains so
shifting beat 0 in is a one-line change, but nothing in the app uses it.

Status: `npm test` green; verified in a browser by the user. Remaining
known issues:

- Dead code left behind: `renderRiffTimeline` + `setRiffPlayhead` in
  `render.ts` have no live caller (`timelineEl` in `riff-main.ts` is only
  ever `null`), and `scripts/smoke.mjs` still asserts the old timeline's
  source shape — it currently guards a renderer the app does not use.
  `stepName()` lost its only UI caller; the function and its tests remain.
- ~~`riff.html` had TWO `#tab-editor` divs~~ — fixed when the page became
  tool tabs (Chords/Tab/Text/Settings, Oct 2 2026): one `#tab-editor` now.
  The chord panel's duplicated intro paragraph is deduped too. (#tab-editor
  itself was then REMOVED the same day — the click-grid was redundant with
  the track; the Tab tab is now just the note-chip palette plus how-to.)

**Phase 2 — drag-and-drop editing (landed, Oct 2 2026, `1374888`).** The track is no longer read-only: chord regions drag to a new
bar (**replace** — the user's call over swap: the target bar's chord dies,
the source bar becomes a rest), and note regions drag to a new (string,
column) (**fret-preserving** — the user's call over pitch-preserving: a
literal tab gesture, the digit travels and the pitch follows). Every drop
rewrites the NOTATION TEXT (it stays the single source of truth) via the
pure translators in `src/track-edit.ts` and the existing
applyProgression / updateTabLanes machinery, then re-renders. The drag
itself is `src/dnd.ts`, ~80 lines over the native HTML5 API — its reason
to exist: `dataTransfer` is unreadable during `dragover`, so a module-level
session carries the payload to the zones. The drop indicator positions with
the same timeline geometry as the regions, so the slot it shows is the slot
the drop writes. **New notation: `-` in the chord stream is a rest bar**
(no chord event, bar preserved) — replace semantics needs it, because a
positional stream cannot otherwise leave an empty bar. A TRAILING rest
is still a bar (`totalBeats` also counts chord tokens). Pins survive rests: they
are index-aligned with chord EVENTS and rests are not chords (and since Oct
3 the pin array is rewritten alongside the token edit — `movePins` for a
chord move, `insertOrReplacePin` for a chip add; previously a move
dropped/misaligned pins and an add overwrote one). Tests:
`tests/track-edit.test.mjs` (translators, incl. the 2-digit-fret shadow
rule), rest bars in `tests/riff.test.mjs`, `beatAtFraction` round-trip in
`tests/timeline.test.mjs`. A **builder palette** (chord chips + 12 note
chips, draggable onto the track) and an **Undo button** (stack over the
notation, capped at 50 — native textarea undo dies when script sets
`.value`) landed in the same slice; region resize (the model has no
explicit durations) and delete-by-drag-off did not. Verified in a browser
by the user.

**Tool tabs (Oct 2 2026, same commit).** The riff page is no longer one
long scroll: the track + transport stay on top, and everything else lives
under a tab strip — each tool an editor over the same notation string.
It started as Chords/Tab/Text/Settings; the Tab tab (a redundant click-grid,
then a note-chip palette) was dropped the same day in favor of
**click-to-edit on the track itself**: clicking a string lane pops a small
input at that column — a typed fret writes there, an empty entry deletes.
Watch two gotchas that this exposed:
`.fingering-panel { display: flex }` used to BEAT the `hidden` attribute,
so every panel showed at once (now `[hidden] { display: none !important }`
in style.css, guarded by smoke), and the page briefly carried TWO
`#tab-editor` divs (only the first mounted).

**Audio baseline (unchanged, on `main`):** all approved audio work is merged
into `main` (and pushed to `origin/main`): the physical string core (commuted
triangle pluck at per-string `pickPos` → fractional-delay allpass → two-stage
damping/`decay`), per-string scrape shape (`pickBright`/`pickDecayMs`), the
song/progression mode, and — the current default sound — the **smplr sampled
guitar kit** (progress 21), which the user ear-approved on the live site:
guitar voicings play a real GM steel-guitar kit, and `ready: true` +
`kind: "kit"` events confirm it. A second **classical-nylon** kit (progress 22)
and a hardened debug harness (what-just-played readout, engine-aware
comparison, `?selftest=1`) are also on `main`. `dev-audio` and `song-mode` are
merged ancestors kept for history. **Parked after user listening:** piano
register identity (still reads as "one sound"), the *synthesized* convolutional
body IR (beat/wobbled badly by ear twice and was reverted), the recorded-string
sample bank (progress 20 was verdicted "not sounding good" — the kit is now
the second engine), and progress 23's sliced-kit pivot (the extractor exists and
is verified against a synthetic bank, but no real `.sf2` is available, the
preset intent was never written down, and redistribution licensing is
unresolved — **do not build on it** unless the user asks for sample quality
again). **Backlog (discuss before building):** the pitched pre-ring "slap" (the
rest of Lead C), Lead D (spatialization), and the muted-string "thunk".

**Big pivot — smplr sampled guitar (progress 21).** Ear-check of the six
recorded-string setups (progress 20) landed as "just not sounding good" — the
*source* was the six bedroom laptop-mic recordings, not the API. Per the user's
explicit choice the app now plays guitar voicings from a real, consistent GM
steel-guitar kit via **smplr** (purpose-built Web Audio sampler, `smplr@1.0.0`,
the app's first runtime dependency). The kit (`assets/guitar-steel-ogg.js`,
MusyngKite `acoustic_guitar_steel`, ~2.6 MB, MIDI.js `MIDI.Soundfont` format) is
self-hosted and shipped by the existing Pages `assets/` workflow; a second
classical-nylon kit (`assets/guitar-nylon-ogg.js`, progress 22) ships the same
way, selectable via the "Guitar sample" button in the app and a radio in the
harness. The vendored smplr build (`assets/smplr.mjs`, `/dist/index.mjs` copied
as-is and
imported **module-relative** — the app ships unbundled ESM, so a bare `"smplr"`
specifier would 404 and `node_modules/` isn't deployed; the relative import
works from the root app, the `/debug` harness and the `/guitar-thing/` Pages
subdir). Design: the kit is fetched **once** and **decoded a SINGLE time** —
    all 88 notes go through `decodeAudioData` once (smplr's own `Soundfont`
    would fetch+decode the kit once PER INSTANCE, i.e. 528 decodes — the
    redundancy that made a fresh page's first play land on the synth fallback
    on slower devices) — then **six per-string `Instrument` instances share the
    decoded `Map<noteName, AudioBuffer>`**, each writing into its own
    `[gate → StereoPanner]` chain onto `graph.master`
    (bypassing body EQ/IR/room like the samples, since a real guitar already
    carries body and room). The kit text is parsed in a tiny `parseSoundfontJs`
    (slice between the literal's first `{` and final `}`, strip each value's
    `data:...base64,` prefix, `atob`) and decoded with live progress ticks
    (smplr's progress only reports AFTER decode). A failed decode — e.g. Safari
    lacks ogg/vorbis — skips that note; ready only gates routing once every
    string's instrument is loaded, and a failure reverts the engine to
    samples/synth. Decoded buffers are cached per-context (`decodeCache`
    WeakMap), so a mode-toggle engine rebuild on the same context doesn't
    re-decode. The music is unchanged: root/color
    `roles` reach the sampler as **velocity**, gates hold silent from t=0 (the
    one‑sound guard still ours), the treble-first strum spreads, and each string
    sits a fixed stereo seat (low E left → high E right). Engine select
    `config.engine.mode` (`"smplr" | "samples" | "synth"`, default `"smplr"`) plus
    `setEngineMode()` (exported; the harness radio uses it); the K–S synth and the
    recorded-string bank remain selectable for A/B and double as fallbacks while
    the kit loads or for notes no sample covers. The kit is **pre-loaded on page
load** (`preloadGuitarEngine()` — builds the graph + starts the 2.6 MB
fetch/decode on `DOMContentLoaded`, no gesture needed; the context is simply
created suspended), and a play that lands mid-decode **waits for it, bounded**
(`awaitKitIfLoading(8000)` in `playVoicing`) so the very first click of a
session routes to the kit instead of the samples/synth fallback — the race
that made a fresh page's first strum sound like the old engine. A stuck/failed
kit times out into the fallback after ~8s. `getSmplrStatus()` reports
`{ mode, ready, loading, progress }`; "loading" means the engine is built but
decoding (smplr's progress only ticks AFTER each instance's decode, so it
reads 0/0 through the whole decode phase — the harness status text says
"kit decoding…" during it). The kit path is exercised by
`scripts/audio-sched.mjs` via
`globalThis.__SMPLR_FAKE__` (a stub smplr that records `start()` calls — the
real package would fetch/decode a 2.6 MB kit under Node), asserted: six kit
voices, notes = fretted midis, root/color velocities, fixed distinct pans,
silent-from-zero gates, strum spread. **Ear-approved by the user on the live
site (Sep 2026)** at `/debug/audio-debug.html` ("Guitar engine" row) — kit vs
recorded-samples vs synth; debug events carry `kind: "kit"` + `velocity`.
The recorded-string bank (progress 20) is now the *second* engine, not the
target: the stored body IR should be **cleared**; the attack-bloom/sustain
numbers are superseded in priority by the kit.

## Commands

- `npm run build` — compile TS (`src/` → `dist/` via `tsc`, tsconfig at repo root).
- `npm start` — build, then run `node server.mjs` (zero-dep static server, port 5173).
- `npm test` — build + `node scripts/smoke.mjs` (imports compiled `dist/`, asserts
  theory/fingering invariants + perf) + `node scripts/audio-sched.mjs` (stubs Web
  Audio to assert the voice-graph strum/gating invariants) + `node --test` (unit
  tests in `tests/`: the riff parser as a user-facing surface, the transport's
  playhead/scheduler split, and the timeline geometry that keeps notes and
  playhead on one scale). Always run before declaring a change done.
- `node server.mjs` directly to serve without rebuilding.
- `npm run here` — print the current branch/commit, whether `dist/` was built
  from it, and whether anything is unpushed. Run this first when picking up
  work on a different branch.
- `npm run debug` — build, then serve so the audio harness at
  `/debug/audio-debug.html` works.

The app is served over HTTP (`http://localhost:5173`). ES modules do not load from
`file://`, so the static server is required to try the UI.

## Deployment (GitHub Pages)

The live site is https://matteleuteri.github.io/guitar-thing/. It is **not** built
from the local `dist/` (that folder is gitignored). CI owns it:

- `.github/workflows/pages.yml` runs on every push to `main`: `npm ci` → `npm run
  build` → copies `index.html`, `riff.html`, `tuner.html`, `style.css`, `dist/`, `debug/`, `assets/` into
  `_site/` → uploads as a Pages artifact → `actions/deploy-pages`. No secrets
  used.
- Live site updates a minute or two after a push. `gh run watch` on the latest
  run, or the Actions tab, shows progress/failures.
- **Pages serves `Cache-Control: max-age=600` with ETags, and the app ships
  UNBUNDLED ESM** — every module file has its own 10-minute freshness timer,
  so for up to ~10 minutes after a deploy a browser can mix a fresh
  `track.js` with a stale `timeline.js` from the previous deploy and die on
  an import mismatch (`... does not provide an export named ...`). It has hit
  the user twice (the second time on the `b892b39` deploy). The fix is a hard
  refresh (Ctrl+Shift+R); it also self-heals within 10 minutes. Pages cannot
  set custom headers, and versioned asset URLs would not help (the HTML
  itself sits inside the same 10-minute window), so "hard refresh after each
  deploy" is the standing cost — say so whenever you hand a deploy over to
  be checked.
- Local development is fully independent: edit → `npm run build` → `node
  server.mjs` → `localhost:5173`. Committing without pushing never affects the
  live site.
- All asset paths in `index.html` (`style.css`, `./dist/main.js`, `debug/`),
  `riff.html` (`./style.css`, `./dist/riff-main.js`) and `tuner.html`
  (`./style.css`, `./dist/tuner-main.js`) are relative, so the
  `/guitar-thing/` subdirectory hosting works unchanged. **The workflow copies
  pages by name** — a new page that is not in its `cp` line is a 404 in
  production and nothing local would notice. `smoke.mjs` asserts `riff.html`
  and `tuner.html` are in the list. The
  audio catables (`assets/guitar-steel-ogg.js`, `assets/smplr.mjs`) ship the
  same way — see the Audio section below.

## Riff builder (the active work)

**It is its own page** — `riff.html` + `src/riff-main.ts`, linked from
`index.html`. The user asked to diverge from the finder page because that page
was "already busy" (their words); Riff is no longer a `<option>` in the Mode
select and `main.ts` carries no riff code at all. Two entry points, one
`style.css`.

**The voicing browser is the reason it is a separate page.** A chord name is
pitch classes only, so the frets were always a guess by `planGuitarSong` — the
user asked three times why the tab of a chord was not shown, who chose it, and
whether the input box could specify it (it could not: `C x32010`, `C/x32010`,
`C[32010]` and `C:x32010` were all rejected as chord names). The answer was
"the app chose it, silently", so the page gives them the chooser.

- **Pins** (`planGuitarSong`'s last argument, `VoicingPin[]`) are index-aligned
  with the chord stream and each carries the chord `name` it was made for. The
  name is re-checked on every parse, so editing the progression **drops a pin
  that no longer refers to the chord under it** rather than silently re-voicing
  a different chord. A pin is a command, not a preference: a shape the span
  cannot play throws `PinError` with a legible message instead of falling back
  to auto, because a silent fallback leaves you hearing a shape you did not pick.
- **`rankGuitarVoicings`** is the browse list, and it is the DP's own candidate
  set, so stepping cannot land on something the search would have refused.
  Order: movement cost asc, then **more strings sounding**, then **lower on the
  neck**, then shape. The tie-break is load-bearing: with no previous chord
  every candidate costs 0, so an alphabetical fallback put the search's own pick
  at rank 350 of 400 and made ◀ ▶ walk *deeper* into the thin tail. Because the
  order is best-first, the picker also needs a `best ▲` jump — the arrows alone
  cannot get you off a deep rank.
- From Oct 6, the VISIBLE browse list is re-sorted fullness-first (most
  sounding strings at the top) on top of that cost-anchored order, and a
  chord tab OPENS at that fullness-sorted list[0] rather than the shipped
  plan's shape. The root-bass checkbox defaults ON for stripping lists to
  root-bass voicings; it does not gate the sort.
- `chordShape`/`parseChordShape` live in `fretboard.ts` (with the frets they
  format) and a shape is the *identity* of a pin, so a pin is printable,
  copyable and testable.
- `rankGuitarVoicings` returns `sounded`/`top` so the UI can say "3 strings"
  and "347 fuller voicings sit above it" instead of just "350 of 400", which
  reads as a bug rather than as the cost function's missing term.

## Riff notation (the parser)

The user's goal: type what they want to hear, hear it, then learn it by hand.
**One model covers chords and riffs** — an event is a set of notes with a start
beat and a *strum width*, so a block chord is width `0`, a strum/arpeggio is a
positive width, and a riff is a run of one-note events. Song mode is just the
degenerate case (one event per bar, fixed width). Don't build a second
"riff mode" concept; extend `RiffEvent`.

**Notation — "chord stream + tab lane"** (the user's choice, over free note
names, a chord sheet, or MIDI import). `parseRiff(text, options)` in
`src/riff.ts` returns a `Riff`; both notations may appear in one document and
their events are **unioned on one beat grid** (a chord line and a tab lane at
the same beat both play — deliberately additive, and it is what a chord chart
printed above tab means in a songbook). The user called the union unintuitive,
and the *concept* was never the problem: the two lines are measured in
different units (a chord token per **bar**, a tab **character** per column) and
nothing in the text showed where a bar boundary fell, so `C` and the tab's first
note being the same instant had to be counted out by hand. Fixed by making the
alignment visible, not by changing what plays — see the bar ruler below.

```
tempo 96        # directives: tempo|bpm, bar, step|grid, strum, release
bar 4           # beats per bar (default 4)
step eighths    # how long one column lasts (default: an 8th note)
strum 55        # default strum width ms for multi-note events (0 = blocked)
release 1200    # damp each note 1200ms in; 0/absent = let ring (default)
  D       Bm      G       A    # a chord line: one chord per bar, padded onto
                                # the ruler's marks (padding is cosmetic —
                                # whitespace separates the chords either way)
e|7---7---9---9---10--10--9---7---|
B|----------------5---7---7---5---|
G|--------------------------------|
```

Tab rules: lanes are `e`, `B`, `G`, `D`, `A`, `E` (index 0 = **low E**, the
`STRING_LETTERS = "eBGDAE"` order reversed for reading); a character column is
one step. **Every character is one column, spaces included** — `-`/`.`/`_`/space
= rest, `x` = mute, 1–2 digit frets (a 2-digit fret occupies two character
positions), and `'`/`?`/`b`/`h`/`p`/`~`/`*` are accepted as articulation marks
but **currently ignored** — don't treat them as a feature. A space used to be
*dropped* instead of holding its column, which slid every following note one
column left of where it was printed and made two space-separated lanes of equal
length fail the width check; `LANE_LINE` now takes the body raw and `laneCells`
pushes a rest for it, and the length error tells the user to pad. A lane that
opens `e|` without closing its pipe is reported as such instead of falling
through to the chord stream and dying as `Unknown chord "e"`.
Chord voicings reuse `planGuitarSong`'s DP so the hand moves as little as
possible; tab events are the explicit-string escape hatch. Note names are
resolved to *frequencies* via `tuning[stringIndex] + fret`; there is no raw
Hz/MIDI input yet. A `-` token in the chord line is a **rest bar** (no chord
event, bar preserved — positions are token indices); it exists so a chord
dragged off its bar leaves an empty bar instead of shifting every chord
after it. A trailing rest is still a bar (`totalBeats` counts chord tokens
as well as lane width), a
rest-only stream renders as a valid zero-event riff with a warning
(so Clear track keeps the grid visible), and pins are aligned with
chord EVENTS so a rest never shifts them.

**The bar ruler is the shared axis (`renderRiffGrid`), and it is aligned in
CHARACTERS.** It sits directly above the textarea and marks each bar at
`LANE_PREFIX + bar * (beatsPerBar / stepBeats)` in `ch` — 2, because a lane body
starts after its `e|`. `ch` is exact in a monospace font, so this only holds
while the ruler and the box agree on font-family, font-size and left padding;
those three live in ONE rule (`#riff-text, .riff-grid`, with
`--riff-box-pad`) precisely so the alignment cannot be broken by editing one
selector. **Do not give the ruler its own font/padding literals** — that is the
whole failure mode. The shipped example is padded so each chord token lands on
its bar's mark, and `scripts/smoke.mjs` asserts that alignment (token column ==
`2 + bar * perBar`, lane is a whole number of bars) rather than trusting an
eyeball: it is invisible when it drifts.

**An auto-voiced chord prints its shape, and the shape is bad.** The box says
`C`; the voicing DP picks the frets. They were always computed (a chord cannot
sound without them) and drawn in the timeline, but neither is where you look
when reading a progression, and a voicing you cannot see is one you cannot
check — so the readout has a `chordShape` column (`xx201x`, low string first,
`x` = muted, from `riff.ts` so it is testable). Printing it exposed the actual
bug: **`guitarTransition` (`song.ts`) charges nothing for a string muted in
BOTH voicings**, so muting is free and the shortest path through `D Bm G A`
collapses to three strings (`C = xx201x` where a guitarist plays `x32010`).
That is a real sound problem — a thin, hollow chord — and a change to the cost
function, so it is a musical decision and is NOT made here. `smoke.mjs`
asserts the shapes are printable and that the string-dropping is really
happening, so it cannot regress unnoticed.

**The readout groups by MOMENT, not by event.** A chord and a tab note on the
same beat is one thing you hear, and printing it as two rows at the same
beat/time read as a duplicated entry — which is most of why the union felt
arbitrary. `renderRiffReading` now collapses equal-beat events into one row
spelled `C + 5 | xx201x | E3 G3 C4 with A4 on top`, tagged `chord + tab`. Only a chord
and a tab event can share a beat (chords land on `index * beatsPerBar`, tab
events on `column * stepBeats`, one event per column), so a run of equal beats
is always at most a chord plus a lane — but the grouping is written generally
rather than assuming a pair.

**The grid is named, not counted (`stepValue`/`stepName`).** `step 0.5` is a
count of *beats*, which is not how anyone says rhythm out loud, so `step`
(and its alias `grid`) also takes a note-value name — `quarter`, `eighths`,
`sixteenths`, `eighth triplets`, `16ths`, `1/8`, `triplet 8ths` — normalized
through one `STEP_NAMES` table that `stepName()` reads back for the UI, so
what the readout calls the grid is exactly what the notation can ask for. Two
traps this replaced, both silent: `Number.parseFloat("1/8")` is `1` (a
sixteenth silently became a quarter), so only a **whole** numeric string counts
now; and the ordinal rewrite missed `16ths` because `\b` never matches between
`th` and a plural `s`. Any directive may carry a trailing `#` comment, so the
value is split at the comment marker *before* anything reads a number — the
docs annotate every example that way.

**The notation box is live, and Play is honest.** `riffText` has an `input`
listener → `refreshRiff()` (debounced `RIFF_EDIT_MS` 300 ms: a re-voice of the
chord stream per keystroke is wasted work and error text that updates per
character fights the typing), and `startRiff()` **re-plans before playing** so a
click can never play a stale plan and an unparseable box reports why instead of
being a silent no-op. Editing stops playback, like every other notation/settings
change — otherwise the redrawn timeline and the ringing loop would silently
disagree about what is playing.

**Timing.** `src/transport.ts`'s `RiffTransport` is a lookahead scheduler
(25 ms tick, 0.3 s horizon) that books every note on `AudioContext.currentTime`
— **not** `setTimeout`, which is what made the old song mode jittery. It takes an
injected clock + `TransportTicker` purely so `scripts/smoke.mjs` can drive it
deterministically. The loop is **half-open** `[start, end)` so a loop boundary
never double-fires or drops an event, and the loop period is computed from the
*scheduled* end (not the wall clock) so long loops don't drift. Per-event
`strumMs`/`releaseMs` ride on `playVoicing(frets, tuning, { when, strumMs,
releaseMs })`, which clamps a past `when` forward and keeps the old 2-arg
signature working.

**Two audio gotchas the transport exposed (both now regression-tested in
`scripts/audio-sched.mjs`).** `strumMs: 0` means "all at once", so *both* the
strum jitter and the per-voice `micro.jitterMs` are suppressed when the width
is 0 — otherwise a "blocked" chord smears a few ms and a riff trainer that lies
about simultaneity is useless. And `releaseMs` is **kit-only** today: it ramps
the smplr per-string gate down, while the sample/synth fallbacks still ring out.

**The kit gate's note-off must never cancel the note's own attack** (this was
the "each beat is short and abrupt, the notes don't ring out together" bug).
The gate is a *persistent* per-string `GainNode`, so a note-off is scheduled
onto automation that a later note shares. `release()` used to
`cancelAndHoldAtTime(at + attack)` — but the attack ramp **ends** exactly at
`at + attack`, and the spec counts a ramp by its endpoint, so the hold deleted
the attack and re-anchored the pre-attack silence: the gate went
`0.0001 → 0.0001 → down` and the note never opened at all. With `release 400`
in the shipped notation, most notes of the riff were **silent** (measured: peak
`0.0001`, −80 dB) and a few were a 400 ms blip. Two rules came out of it:
`release()` now *appends* the fade (a ramp interpolates from the previous
event's value, which is the attack reaching its peak — so the shape is "attack,
hold, fade"), and `play()` calls `cancelScheduledValues(time)` first, because a
re-strike otherwise inherited the previous note's still-scheduled note-off and
got cut mid-ring (measured: −69.6 dB, 450 ms in). `scripts/audio-sched.mjs`
now models the automation timeline (`valueAt`) and asserts the *envelope* — a
released note reaches its peak and then falls 40 dB, the fade is a fade and not
a step, and a re-strike is still ringing 450 ms later. All four fail on the old
code. The lesson generalises: **read automation CALLS and you cannot see this
class of bug — replay the curve.** The shipped notation also dropped `release`
entirely (let ring is the parser default and what a real guitar does); 400 ms
was staccato even once it was audible. Known characteristic, not fixed: a
re-strike steps the shared gate to silence in one sample, which can click if the
previous note is still loud — a click-free damp needs a per-voice gain, and the
one-gate-per-string chain is what enforces the one-sound rule.

**The notation we ship is parse-tested.** `scripts/smoke.mjs` reads the Riff
textarea out of `riff.html` and every fenced tab example out of `README.md` and
this file, and asserts each one parses with no warnings. A tab lane's length is
its character count, so a hand-edited example silently breaks the *app's own
default* (it once shipped 26- vs 29-column lanes, and a fresh Riff page opened
on a tab-length error — the parser now pads with a warning instead). When you
touch a notation example,
`npm test` is the check — don't eyeball the columns. Related: a comment marker
only opens a comment at the **start** of a token, so `C Am F#m7 Bb7 # cadence`
keeps all four chords; a mid-token `#` is a sharp.

> **Status (Oct 1 2026): SUPERSEDED in the working tree.** `riff-main.ts` no
> longer calls `renderRiffTimeline` — the unified track view (`src/track.ts`,
> see "In flight" above) renders in its place. The function, its CSS and its
> `smoke.mjs` assertions all still exist and pass, so the suite currently
> guards a renderer the app does not use; delete or repoint them when the
> track view lands. The invariant below is still the law — `src/timeline.ts`
> is its pure-geometry home and `track.ts` obeys the same rule — so the
> lessons are kept verbatim.

`src/render.ts`'s `renderRiffTimeline` is a per-string grid. **The invariant:
everything horizontal is a FRACTION OF THE TRACK.** Notes (`left: %` of the
track), bar marks (`--riff-bar-start` × 100% of the bar track), the loop region
and the playhead all measure from the same box in the same unit, and the step
gridline's period is `calc(100% / var(--riff-cols))` of the track. A note at
`left: 0%`, a bar mark at `--riff-bar-start: 0` and a playhead at
`--riff-head-frac: 0` must land on the same pixel.

**Do not reintroduce a px step into any of it.** The track is `flex: 1 0 auto`,
so it *grows* past its declared `width: calc(var(--riff-cols) * var(--riff-step))`
to fill a wide panel, and *overflows* a narrow one (then the box scrolls).
Multiplying a px `--riff-step` into a position therefore silently put the
playhead, the loop region, the bar numbers and the gridlines on a different
scale from the notes: the error starts at 0 and grows linearly, and the shipped
4-bar riff ended **77px adrift** with nothing thrown, warned or logged. It is
only visible as pixels.

Two more traps in the same function, both silent:

- **`100%` must mean the track.** The positioned children hang off
  `.riff-canvas` (`width: max-content; min-width: 100%`), *not* off the
  `.riff-timeline` scroll viewport — the viewport's width equals the track's
  only in the filling case, and using it left the playhead 19px off by beat 10
  in a 760px box.
- **Never `tracks[row]?.appendChild(group)`.** The note loop finds its rows
  with `box.querySelectorAll(".riff-track")`, so the canvas must be attached
  to `box` *before* that runs; a detached canvas makes the list empty, every
  note computes a negative row index, and the optional chain discards **every
  note** — the timeline renders bars, rows and no notes, with no error. An
  out-of-range row falls back to `tracks[0]` so a group is always visible.
  A note's position is its **exact beat** as a fraction of the loop, never
  `round(beat / stepBeats)`: a tab event's beat *is* a column, but a chord
  lands on a bar line, which is only on-grid when `beatsPerBar / step` is whole
  (`bar 5` with `step 0.75` put a chord 15px from the playhead).

`scripts/smoke.mjs` asserts all of the above as source shape (run against
`dist/render.js` with comments stripped, so a comment *quoting* the old broken
line does not read as the line still existing). **Layout still needs a browser
to verify** — these checks cannot see a pixel, and the failure mode is
invisible to every runtime signal. Measure with real `getBoundingClientRect()`
comparing each note's *centre* to the playhead, at a width that scrolls and one
that fills, and assert the note COUNT: a probe that skips missing notes reports
"perfect" for an empty timeline.

## Note identifier (tuner.html)

**Its own page, and the only one that takes input from the world instead of
from a form.** The user asked "what note am I playing" and it is answered by
listening to the microphone: `getUserMedia` → `AnalyserNode` →
`getFloatTimeDomainData` on a `requestAnimationFrame` loop → `detectPitch` →
a big note name, the octave, Hz, cents deviation and a needle meter.
**Single notes only** — a strummed chord has no one fundamental, so the page
says so rather than pretending. It reuses `theory.ts` (`noteLabels`) for the
spelling; it does not touch `audio.ts` at all (playback and capture are
unrelated paths).

- **The detector is YIN, and the reason is octave errors.** The obvious
  detector is autocorrelation, and the obvious version *fails here*: raw
  autocorrelation peaks again at every multiple of the period, and because a
  longer lag compares fewer samples the tallest normalized peak is often an
  octave (or two) **down** — during development a clean 440 Hz tone read as
  110 Hz and a 329.63 Hz tone as 82.41 Hz, with clarity `0.9999` (i.e. it was
  confidently wrong). The fix is the cumulative-mean-normalized difference
  function `d'(tau) = d(tau) / ((1/tau) * Σ d(j))`, whose first dip below a
  threshold is the fundamental period; YIN picks that first dip, so the
  fundamental wins over its own multiples. A normalized-autocorrelation
  variant is still not enough — it has the same long-lag bias.
- **Two silent traps already paid for.** (1) The scan must fill every lag's
  correlation *before* an early `break` on a near-perfect match, or the
  parabolic interpolation reads an uninitialized `corrCache[lag+1]` (which is
  `0`) and pushes the estimate a half-sample off (440 Hz → 443.18 Hz, +12
  cents). (2) The peak offset is `(c0 - c2) / (2 * (c0 - 2c1 + c2))`; getting
  the sign of `denom` wrong moves the estimate away from the peak. Both are
  tested: `tests/pitch.test.mjs` feeds synthetic sines (with harmonics) and
  asserts the exact MIDI note and sub-5-cent accuracy, that a loud octave
  partial does not become the reported note, and that silence / too-short
  frames / sub-cutoff tones return `null` rather than a confident wrong note.
- **The page needs a secure context.** Browsers only expose
  `navigator.mediaDevices` over `https://` or `localhost`; on a plain
  `http://<lan-ip>` the API is simply absent. `tuner-main.ts` checks for it up
  front and says so in plain words instead of throwing
  "Cannot read properties of undefined". Local dev over `localhost:5173` and
  the live Pages `https://` site are both fine — the LAN-IP case is the only
  one that bites (and it bit the first browser test, which ran on the WSL IP).
- **A real-browser test exists and needs Chrome's fake audio device.** The
  detector is unit-tested in Node, but the mic wiring is not. To end-to-end it:
  launch Chrome with
  `--use-fake-device-for-media-stream --use-fake-ui-for-media-stream
  --use-file-for-fake-audio-capture=<a 440 Hz .wav>` (and, if the page is not
  on localhost, `--unsafely-treat-insecure-origin-as-secure=<origin>` so
  `mediaDevices` exists), click Start, and read the DOM back. Verified: a
  file-fed A4 WAV reads as note `A`, octave `4`, `440.02 Hz`, `0¢`, clarity
  `1.00`, no console errors. Note the debug port only binds loopback, so the
  CDP client must run on the Windows side (see the probe under
  `debug/`-adjacent tooling), not from WSL.

## Structure

- `index.html` (the finder), `riff.html` (the riff builder) + `src/riff-main.ts`
  (its entry point), `tuner.html` (the note identifier) + `src/tuner-main.ts`
  (its entry point) — three pages, dark theme. CSS class prefixes: `fb-`
  (fretboard positions), `cd-` (chord diagram), `riff-` (riff notation/reading
  and `voicing-` for the picker), `track-` (the unified track view), `tuner-`
  (the note identifier), `.diagrams`, `.chord-card`.
- `src/theory.ts` — pitch classes, parsing, tunings, chord-name identification.
- `src/fretboard.ts` — `findPositions` + `findFingerings` (guitar core algorithm).
- `src/piano.ts` — `findPianoKeys` + `findPianoVoicings` (piano core algorithm).
- `src/song.ts` — `parseProgression` + `planGuitarSong`/`planPianoSong`: song/progression
  mode. Parses a chord-sheet line, then picks ONE voicing per chord (from the existing
  engines) so the whole arrangement moves as little as possible — a Viterbi/DP
  shortest path over per-chord candidates. `parseChord` lives in `theory.ts` (inverts
  `CHORD_PATTERNS`: root + `#`/`b`, quality suffix incl. `M`/`Maj` aliases, optional
  `/bass` → `ParsedChord{name, root, bass, pitchClasses}`). Per-chord costs: guitar = per-string
  `|Δfret|` + mute-change penalty + small hand-position jump, piano = sorted-key
  `Σ|ΔMIDI|` + extra-key penalty; slash-chord bass is a soft preference (lowest note
  should match). Chords whose frets/keys are identical to the previous chord are
  reported as "held" and highlighted (`.cd-held`/`.kb-held`). Candidate budget is
  capped (`SONG_CAP` 400, `cap` min applies) which may make the DP myopic past the
  low-fret window — note this before "global" claims.
- `src/render.ts` — DOM builders: `el()`, `colorFor()`, `renderPositions()`,
  `renderChordDiagram()`, `renderPiano()`/`renderPianoVoicing()`, finger/barre helpers.
- `src/audio.ts` — public sound API (`playVoicing`, `playNotes`, `stopAudio`);
  lazy `AudioContext` + shared graph, worklet loading, per-note scheduling.
- `src/synth/config.ts` — single `PluckAudioConfig`/`DEFAULT_CONFIG` with every
  sound knob (string sustain/brightness, pick attack, scoop, detune/jitter/peak,
  body EQ, room tail, ring length, + `life`/`thump` — see progress 15).
- `src/synth/pluck-worklet.ts` — `registerProcessor("pluck-string")`: a
  Karplus–Strong physical string running on the audio thread. Self-contained:
  must NOT be imported by main-thread code (its `registerProcessor` would crash);
  `audio.ts` loads it with `audioWorklet.addModule(new URL("./synth/pluck-worklet.js", import.meta.url).href)`.
  Gotcha (bit us): node options arrive as the **processor constructor argument**;
  there is no `this.options` — read `options.processorOptions` in the constructor.
- `src/synth/smplr.ts` — the sampled-guitar engine (progress 21): one GM
  steel-guitar kit fetched ONCE (a once-caching wrapper around smplr's storage)
  into a shared smplr `SampleLoader`, then SIX `Soundfont` instances (one per
  string) each writing into its own `[gate → StereoPanner]` chain onto
  `graph.master`. Reads smplr through `globalThis.__SMPLR_FAKE__` so the
  scheduling test can stub it.
- `src/synth/shared.ts` — shared post-string chain: voice bus → body peaking EQ →
  recorded-body-IR convolver (bypass when none loaded) → dry + damped
  feedback-delay room → master gain → compressor.
- `src/synth/ir.ts` — recorded body-IR helpers (mono mix, linear resample,
  onset-trim, length cap, peak normalize, WAV encode/decode, base64). Pure; the
  audio pipeline uses them via `audio.ts` (progress 19).
- `src/synth/samples.ts` — the real-guitar sample bank (progress 20): six
  recorded open strings, stored 24 kHz mono, consumed by `audio.ts`'s
  `scheduleSampleVoice`. Captures trimmed → capped to a pitch-tapered tail →
  fade → normalized; the onset is located by **cumulative energy** (first 5%
  of clip energy) because laptop AGC swells the lead-in and a stop-click at
  the clip's end spikes the last few percent — both would fool a dB-floor or
  steepest-rise trim; a tail-half 10 ms bin far above its neighbours is
  scrubbed outright (`scrubTailClicks`). Level is normalized to the sample
  peak of the *first 95%* so an end-of-clip click never shrinks the whole
  note (clamped to ±1). Mapping is **nearest recorded string in pitch**
  (`nearestSample`), so the whole fretboard plays from six samples; persists
  to localStorage (`guitar-thing.string-samples`). Stored banks are RE-processed
  on load, so a code change to the import repairs existing captures without
  re-recording. No shipped fallback bank: the recorded bank was verdicted "not
  sounding good", so a fresh origin plays the K–S synth instead.
- `src/riff.ts` — riff-trainer model (`Riff`, `RiffEvent`) + the "chord stream
  + tab lane" parser. See "Riff trainer" above.
- `src/transport.ts` — `RiffTransport`, the lookahead scheduler behind the riff
  builder's playback (injected clock/ticker so the smoke test can drive it).
  Carries `TransportOptions` (`metronome`, `countInBars`, `leadInBeats`) and
  a `onClick` callback.
- `src/tab-overlay.ts` — `buildOverlay(riff)`: pure chord/tab overlay logic,
  extracted from `riff-main.ts` so it is testable without a browser.
- `src/timeline.ts` — pure timeline geometry (`trackFraction`,
  `noteLeftPercent`, `barMarkFraction`, `stepColumns`,
  `gridlinePeriodFraction`): every horizontal position as a fraction of the
  track, no DOM, no px. Also home of `LEAD_IN_BEATS` — the empty beats the
  track would show before the music starts (0 since Oct 3; kept as
  plumbing, exercised by the transport tests).
  Unit-tested in `tests/timeline.test.mjs`.
- `src/track.ts` — `renderTrack` + `setTrackPlayhead`: the unified track view
  (bar ruler + chord lane + string lanes + loop + playhead on one canvas,
  DAW-style regions). In flight — see "In flight" at the top.
- `src/track-edit.ts` — pure drag-and-drop edit translators
  (`chordTokensFromText`, `moveChordToken`, `tokenIndexForChordOrdinal`,
  `moveLaneNote`, `movePins`/`insertOrReplacePin`): a drop on the track
  translates to a notation-text edit here, then the usual machinery
  re-renders. The pin translators keep voicing pins aligned with the
  chord events across moves and adds (rests hold no pin); before them a
  move dropped/misaligned pins and an add overwrote one. Unit-tested in
  `tests/track-edit.test.mjs`.
- `src/dnd.ts` — the app's only drag-and-drop machinery: a thin wrapper over
  the native HTML5 API with a module-level drag session (`dataTransfer` is
  unreadable during `dragover`).
- `src/main.ts` — UI wiring, form handling, guitar/piano orchestration (the
  finder's entry point; no riff code).
- `src/riff-main.ts` — the riff builder's wiring: notation editor, voicing
  browser + pins, transport (its entry point).
- `src/pitch.ts` — the note identifier's monophonic pitch detector (YIN). Pure
  arithmetic over one PCM frame: `detectPitch(samples, sampleRate)` → the
  fundamental Hz, nearest MIDI note, cents, clarity and RMS, or `null` for
  silence/aperiodic input. Unit-tested in `tests/pitch.test.mjs`.
- `src/tuner-main.ts` — the note identifier's wiring: mic capture
  (`getUserMedia` → `AnalyserNode`), a `requestAnimationFrame` read loop, and
  the note/cents readout (its entry point).
- `scripts/smoke.mjs` — Node checks of the compiled theory/fingering output.
- `scripts/audio-sched.mjs` — Node checks of the compiled audio *scheduling* graph
  (stubbed Web Audio): every voice must be silent from t=0 until its strum slot,
  the strum must spread over time, and each voice must have a distinct
  brightness/attack/role. This is the regression test for the "one sound" bug below.
- `server.mjs` — zero-dep Node HTTP static file server (root = cwd), plus a
  `/__git` route returning the live branch/commit/dirty state (never cached).
- `scripts/build-info.mjs` — post-build step writing `dist/__build.json` with
  the branch, commit, subject and timestamp the build came from. Best-effort
  (the Pages deploy runs it too, where git may be shallow), so it never fails a
  build. **Why it exists:** `dist/` is gitignored, so switching branches leaves
  the *previous* branch's build being served and tested. The stamp is compared
  against `/__git` so the ear-check page can shout "STALE BUILD" instead of
  letting you judge the wrong code. `npm run here` does the same check in a terminal.
- `fret-hand.html` + `hand/` + `docs/finger-skeleton-model.md` +
  `docs/chord-fingering-transitions.md` — standalone 3D fret-hand page (76 chord
  shapes: 23 approved base shapes + 53 generated movable E/A-shape barres giving
  all 12 roots × 5 core qualities = 60/60 coverage), now a thin shell loading the
  Rust/WASM engine in `hand/` and a WebGL2 viewer (`hand/web/viewer.js`). The
  chords are saved in `hand/web/chords.json` (`guitar-thing-hand-chord-v1`:
  root/quality/variant, window_fret, frets, barre, handOffset, finger placements)
  so future work can build on and interpolate between them; `window_fret` frames
  the 5-fret board at a movable barre's absolute position so the hand pose is
  identical up the neck, while the neck continues back to the real nut + headstock
  with head-side fret numbers so the head direction stays visible. The headstock
  proportions come from the user's Blender edit of the GLB (`HEADSTOCK_LENGTH`
  4.055, pegs 0.845/2.092/3.339 from the nut, strings reaching 3.113 back —
  round pegs, not the object-scaled ovals Blender produced); `mesh.rs`'s test and
  `smoke.mjs` guard them. `node scripts/gen-hand-chords.mjs` regenerates both the
  JSON catalog and `hand/crates/hand-core/src/barre_chords.rs` from the E/A-shape
  templates (skipping fret-1 duplicates of approved base shapes). The viewer's
  Root / Quality / Fingering button picker (`hand/web/viewer.js` + pure
  `hand/web/picker.js`) reads that catalog; `picker.js` enables any Quality with
  a shape in some variant and auto-selects an available Fingering (C minor is
  A-shape only, so it must not be greyed out while Standard is selected).
  `scripts/smoke.mjs` checks coverage, spelling, window labels, picker reachability
  and WASM alignment.
  `hand/` is a Cargo workspace: `hand-core` (pure Rust: fixed-length skeleton, planar IK,
  whole-hand accommodation, procedural meshes, GLB export) and `hand-web`
  (wasm-bindgen API). Rebuild the committed pkg after Rust changes with
  `cd hand && cargo test && cargo build -p hand-web --target wasm32-unknown-unknown --release && wasm-bindgen --target web --out-dir web/pkg target/wasm32-unknown-unknown/release/hand_web.wasm` (requires rustup + wasm32 target + wasm-bindgen-cli; `hand/target/` is gitignored).
  Pages copies `hand/web` to `_site/hand/`; the repo ships the built pkg so CI
  needs no Rust toolchain. User's choice (Dec 2026): keep the lean asset-free
  WebGL2 viewer, do not add Three.js or a Rust rendering crate. **Pose invariant (Dec 2026):** phalanx lengths are
  FIXED constants (`FINGER_LENGTHS`, `THUMB_LENGTHS` in
  `hand/crates/hand-core/src/skeleton.rs`); posing changes joint angles/dirs
  only, never bone lengths, and the whole hand moves (`hand_offset`) to reach a
  stretch. Every non-barre finger bends in ONE vertical plane (no sideways PIP
  or DIP nudges — that caused repeated user-reported left/right bends); unused
  fingers stand almost vertically in a plane edge-on to the default camera
  (no left/right lean) pointing toward the palm, with near-vertical angles
  decreasing slightly for a tiny inward tip bend, and translate WHOLE in Z with
  a small total cap (±0.12) to clear neighbors (a downward hook through the
  fretboard was the Oct 2026 "bent awkwardly" regression).
  The thumb is non-planar: three fixed 3D unit `dirs` on `THUMB_LENGTHS`;
  `OPEN_THUMB_SEGMENTS` reproduce the last pushed version's open-thumb joints
  exactly at zero offset (the approved reference).
  Barre chords are the exception: a low-arch straight index across fret 1, a
  thumb that clamps the back of the neck (counter-pressure), and a lowered
  wrist/hand position (`barre: true`). Details in `docs/finger-skeleton-model.md`.

Runtime dependencies: **`smplr`** (the sampled-guitar engine, progress 21) —
the app's first runtime dependency; the self-hosted kit is a plain asset.
TypeScript is the only devDependency. No frameworks.

## Key models & invariants (do not break these without asking)

- Notes are pitch-class integers `0..11` (`C=0 … B=11`). See `SEMITONES`/`SHARP_NAMES`.
- Tunings are arrays of MIDI note numbers, one per string, **index 0 = lowest
  (thickest) string** (low E in standard), 6 entries.
- A note at `(stringIndex, fret)` has MIDI `tuning[stringIndex] + fret`, pitch class
  `(tuning[stringIndex]+fret) % 12`.
  `fret 0` = open string.
- `findPositions` returns every matching `{stringIndex, fret, pitchClass}`. The renderer drops
  `fret 0` entries (user request: open notes should not show in the positions grid).
- `findFingerings(chordPitchClasses, tuning, maxFrets, span, cap)`:
  - `chordPitchClasses` is the **full input note set** — every provided note must sound at
    least once. There is exactly one chord per query (user request: "all the notes
    provided instead of only a subset"). Minimum 2 notes (user request).
  - Muted strings allowed (`fret: null`); each sounding string must sound a chord note.
  - At least 2 strings sound.
  - All sounded frets fit in a window of `span` frets (open strings = fret 0).
  - Enumerates per-"anchor" (minimum fret) windows `0..maxFrets-span`; a shape is only
    produced at the anchor equal to its minimum fret (guarantees unique shapes).
  - `cap` truncates; `truncated` flag is returned. Order of fingerings is not
    musically ranked — don't add heavy heuristics without asking.
- `findPianoVoicings(pitchClasses, lowKey, highKey, reach, cap)` — same "one chord from
  the full note set" contract for piano:
  - A voicing is a set of pressed keys (MIDI numbers) covering every note, with at
    least 2 and at most `MAX_KEYS` (10 = two hands) keys.
  - All keys lie within `reach` semitones. Anchored at their lowest key, so each
    keyset is unique. Reaches > 11 semitones can double a pitch class across
    octaves, so coverage is tracked by distinct pitch classes (suffix-union pruning,
    `NODE_BUDGET` guard). `truncated` flag behaves like the guitar path.
- `renderPiano`/`renderPianoVoicing` draw an 88-key-style keyboard (white keys in a
  flex row, black keys absolutely positioned by white-key-count offset).
- Notes are selected from a **12-slot grid** (`#note-grid`; default C·E·G), toggled in
  `main.ts`; colors reuse `colorFor(pitchClass)`. Buttons show both spellings via `noteLabels(pitchClass)`
  (`SHARP_NAMES`/`FLAT_NAMES` in `theory.ts`, e.g. "C#/Db"), used only on the grid —
  dots/cards/legend stick to sharps. The old free-text parsing (`parseNotes`) still
  exists for the smoke tests and the custom-tuning parser (`parseStringMidi`, accepts
  `note + octave`, e.g. `Db3`). Spelling docs live in `README.md` under "Note selection".
- Instrument-aware language: section headings, the span label, and card wording switch
  ("Fretboard positions"→"Keyboard positions", "Chord fingerings"→"Chord voicings",
  span: "frets" vs "keys"). Per-instrument span values are remembered (guitar default 5,
  piano default 12) and restored on switch (`spans`/`SPAN_DEFAULTS`/`saveSpan` in
  `main.ts`, tracked via `currentInstrument` — reading `select.value` in the `change`
  handler gives the NEW value, so save the previous one first).
- `chordName(pitchClasses)` identifies via interval-pattern dictionary keyed from a candidate
  root; prefers the lowest pitch class as root; returns `{primary, alternatives}`.

## Rendering details

- `colorFor(pc)` = `hsl(pc*30 % 360 ...)` — hue is fixed per pitch class so the
  fretboard, legend, and chord dots always agree.
- Positions grid is a **single CSS grid** (`.fb`): columns = string label, nut,
  `repeat(var(--col-count), 1fr)` for frets **1..maxFrets**. Rows are
  `display: contents` (`fb-row`, `fb-fretrow`); the nut is one tall grid cell
  (`grid-column: 2; grid-row: 1 / 7`) between labels and frets. The fret-number row
  is the last grid row and starts at `1`.
- Chord diagram (`chord-diagram`): head row of `×`/`○` markers, body rows for each
  fretted position, finger-number footer, barre annotations, sounding-note string.
  A `▶` play button (`.cd-play`, absolutely positioned top-right; extra right padding
  keeps it clear of the diagram) calls `playVoicing(frets, tuning)`.
- Piano keyboards are sized by one CSS variable `--key-w` (set by the piano-only
  **"Key size (rem)"** input via `applyKeySize` in `main.ts`, default 3). White-key
  width cap, keyboard/board height, and label fonts all derive from it in `style.css`
  with `calc(...)`, keeping the piano ratio; keyboards are capped-width + centered
  (`margin: 0 auto`) so keys don't stretch wide. Black keys render as children of the
  white-key row so their `left: (leftCount / whiteCount * 100)%` stays exact.
- Click-to-play: every keyboard key (`playNotes([midi], true)`) and every
  fretboard position dot (`playFrettedNote(stringIndex, fret, tuning)`) plays
  its own note on click; voicing mini-keyboards are key-playable too, alongside
  their ▶ whole-voicing button. **A dot is a real note on a real string**, so
  it goes through `playFrettedNote` → `playVoicing(…, { strumMs: 0 })` and
  therefore picks its engine (kit → samples → synth) and its string's fixed
  stereo seat exactly like a chord. It used to call `playNotes([midi])`, which
  hands straight to the synthesized worklet — the positions grid kept the
  pre-kit sound while the chords moved to the samples. `playNotes` is now
  **piano-only** (keys, song-mode piano); don't route guitar notes through it,
  it bypasses `scheduleGuitarVoicing` and with it the whole engine chain.
  `audio-sched.mjs` asserts a dot is `kind: "kit"` with the right note/pan.

## Audio

- `audio.ts` is asynchronous internally: `playVoicing`/`playNotes` are called
  from click handlers but each schedules onto a promise chain so the first click
  can await the `AudioWorklet` module load (first sound may lag one click).
- Every note is a `pluck-string` worklet node (Karplus–Strong: the loop's
  buffer is seeded with a *physical* pluck — one period of the string's
  triangular displacement with its kink at `pickPos`, harmonics
  `sin(n·π·pickPos)/n²` — then self-resonates through a fractional-delay
  allpass and a damped delay line tuned to `1/freq`). The processor
  self-stops after `ringFrames`; `audio.ts` frees each node via a timer.
- Voices share one graph (`shared.ts`): voice bus → body peaking EQ (low +
  presence) → recorded-body-IR convolver (progress 19; bypassed when no IR is
  loaded so the approved sound is unchanged) → dry path *and* room tail
  (feedback delay, dampened lowpass) → master gain → compressor → destination.
- **Body IR API** (`audio.ts`): the recorded body lives as PCM + its own sample
  rate (`irSource`) and is rebuilt as a `ConvolverNode` buffer at whatever
  context is playing (live or offline — `renderOfflineVoicing` includes it).
  Loading: on first `ensure()` it restores localStorage key
  `guitar-thing.body-ir` (a base64 WAV). NO shipped asset — the committed
  knock IR (progress 19) was a poor laptop capture that read as "staticy"
  when convolved, so a fresh origin gets the plain EQ body (pure bypass)
  instead. The harness drives
  it live: `setBodyIRFromPcm(pcm, sr)` (the crop window), `setBodyIRBuffer(blob)`
  (an audio file), `clearBodyIR()`, `setBodyIRLevel(0..1)` and
  `getBodyIRStatus()`; `getBodyIRWav()` yields the normalized WAV for
  committing. Import processing (`src/synth/ir.ts`): mono mix → trim to onset
  (−45 dB floor) → cap to `config.ir.maxMs` (1200) → lowpass (`ir.smoothHz`,
  laptop-mic knocks clip/pin full-scale and the saturated edges read as
  "static" when convolved) → attack fade (`ir.attackMs`) → peak normalize to
  0.999. The convolver runs `normalize: false`; with no IR, wet gain stays 0
  (pure bypass).
- **Sample playback (progress 20) — the priority sound.** Guitar voicings play
  from six *recorded* open-string samples instead of (or mixed with) the K–S
  synth. Recording: the debug harness (`audio-debug.html`, "Sample playback"
  section) records each open string once; `setSample(i, midi, pcm, sr)`
  trims/caps/normalizes it (24 kHz mono, tail-capped by pitch so the lows ring
  ~9 s and the highs ~4–5 s, tail-faded, `samples.ts`) and stores it in
  localStorage (`guitar-thing.string-samples`, no shipped fallback bank).
  Playback: `scheduleSampleVoice`
  (in `audio.ts`, chosen per-note in `scheduleGuitarVoicing` when
  `nearestSample(midi)` finds a match within `config.samples.maxShift` (12),
  else the worklet synth takes over) transposes the nearest recorded string by
  `playbackRate = 2^(shift/12)`. Sample voices keep the exact same music as the
  synth: gain gate **silent from time 0** ✝, treble-first strum slots, root/
  color `roles`, bass-left→treble-right pan — but connect straight to
  `graph.master`, deliberately **bypassing** the body EQ / body IR / room (the
  recording already contains the real guitar, body and room). Piano keys and
  single fretboard dots are untouched (samples are a guitar thing).
  Loudness `config.samples.gain`, gate ramp `config.samples.attackMs`;
  harness can toggle off (`setSamplesEnabled`). Debug events carry
  `kind: "sample"` + `midi`/`shift`. `scripts/audio-sched.mjs` asserts six
  sample voices, gates silent from t=0, spread over time, and every shift maps
  a recorded open string to the target note. With the smplr pivot (progress
  21) this is the *second* engine — used in `"samples"` mode and whenever the
  kit isn't yet loaded.
- **The smplr kit (progress 21) — the priority sound.** Guitar voicings play
  from a real GM steel-guitar kit via smplr: `scheduleKitVoice` (in `audio.ts`,
  routed per-note in `scheduleGuitarVoicing` when `config.engine.mode ===
  "smplr"` and the kit engine is ready) calls the engine's `play(midi,
  stringIndex, time, { peak, role, velocity })`. Six `Soundfont` instances (one
  per string) each own a persistent `[gate → StereoPanner]` chain onto
  `graph.master` — homemade gates that hold the one-sound rule (silent from
  t=0, ramp at the strum slot), per-string fixed pans (low E left → high E
  right), and root/color `roles` mapped to sampler velocities. The kit is
  self-hosted (`assets/guitar-steel-ogg.js`, MusyngKite `acoustic_guitar_steel`,
  ~2.6 MB, `MIDI.Soundfont` format), fetched + decoded ONCE into a shared
  `Map<noteName, AudioBuffer>`; six per-string `Instrument` instances replay
  those buffers through smplr's own preset/velocity machinery — no per-instance
  decode, so a fresh page's kit is ready 6× faster than a Soundfont-per-string
  setup would be. `setEngineMode()` switches live; the harness radio drives it
  and `getSmplrStatus()` shows load progress. Debug events carry
  `kind: "kit"` + `midi`/`velocity`. `scripts/audio-sched.mjs` exercises the
  whole graph against a stub (`globalThis.__SMPLR_FAKE__`, incl. a stub
  `decodeKit`) that records `start()` calls.
- Voice separation is deliberate and **systematic**, not random. Each guitar
  string has a fixed identity in `voices[]` (index 0 = lowest/thickest) — not
  just brightness, but a full per-string profile: a commuted-pluck `pickPos`
  (0.75→0.3, near-nut fat → near-bridge bright) that seeds the string's
  harmonics by construction, pickup-style EQ (`eq`: dark lowpass + warm body
  peak on wound strings, rising presence peaks on the plains), a two-stage
  tail (`damping` sustained brightness + `decay` 0.50→0.18 that burns wound
  highs off fast), an attack envelope (`attackMs`: bass thumps in slow, treble
  snaps fast), and a scrape transient with its own color and length
  (`pick` level, `pickBright` highpass ~350 Hz..9 kHz, `pickDecayMs`
  4.5→1.5 ms lows→highs) so onsets separate from sample one. On top,
  `roles.*` accents the root pitch class (root = lowest sounding pc, derived
  inside `playVoicing` — no wiring needed): roots are louder, slightly darker,
  lighter-picked, and ring a touch longer (`rootSustainAdd`/`colorSustainAdd`
  are near-1 additions, not multipliers); color tones get a brightness/pick
  lift so intervals articulate. Only a thin random sliver (`variation.*`,
  deliberately small now) humanizes on top.
- A guitar voicing strums **top string first** (treble → bass, like a
  downstroke) using `strum.pattern` (index = hit position, treble-first):
  the k-th hit starts `guitarMs * sum(pattern[0..k-1])` in, so the treble
  bursts out and a final wide gap "blooms" into the bass string
  (`pattern` default `[0.9, 0.8, 0.8, 0.9, 1.1, 1.4]`), plus random ±
  `strum.jitterMs`; piano keys roll every `strum.pianoMs` (8 ms). Stereo
  sweeps bass-left → treble-right (`panning.spread`). Without all this a chord
  fuses into a single pluck — identical transients collapse into one sound.
- String "ring" is controlled by the loop loss: `sustain` (per-sample loop gain)
  and `string.damping` / `voices[].decay` (two one-pole lowpasses, 0 = bright/long
  harmonics, 1 = dull/short). A `sustain` near 0.9999 holds the level *flat* and
  relies on the ring cutoff to end the note (the "machine wall" tell — see
  progress 17): the measured default is a real decay curve at 0.994..0.997, and
  `ring.baseMs` just needs to outlast it. Raising sustain + brightening damping is
  what stopped chords from reading as one percussive blip.
- Humanization (`startVoice`): random detune (`detuneCents`), start jitter
  (`jitterMs`), and a velocity spread. Attack scoops come from each guitar
  string's `voices[s].scoopCents` (the thick two get one) or the piano
  register's `scoopCents`.
- Piano notes ring apart like the guitar strings do (`playNotes(midis, true)`):
  instead of one flat random profile, each key resolves its own identity by
  *register* from `cfg.piano` (`registerParams` in `audio.ts` interpolates
  `cfg.piano.low` ↔ `cfg.piano.high` — dark/felted/long bass keys →
  bright/snappy/short treble keys, brightness + damping + sustain + attackMs +
  scoop + pick + its own EQ). On top, the same `roles.*` root/color accents as
  guitar (`rootPc` = lowest key's pitch class) and a `panning.spread` sweep
  bass-left → treble-right. The optional second arg keeps single fretboard dots
  (register false) on the old plain profile untouched.
- `stopAudio()` posts a `stop` message to every live worklet node and
  disconnects it (simpler than the old oscillator teardown).
- All knobs live in `src/synth/config.ts` (`DEFAULT_CONFIG`); the documented
  shape of the pipeline is written in that file's header. Strum speed is also
  user-configurable from the UI: the "Strum speed (ms)" input in the guitar
  block writes `DEFAULT_CONFIG.strum.guitarMs` live (0 = all strings at once),
  so audio settings need no code change to A/B.
- **GOTCHA (the real "one sound" bug)**: an `AudioWorkletNode` starts sounding the
  instant it is connected, and a `GainNode`'s `AudioParam` defaults to **1.0**.
  `startVoice` must therefore hold its volume gate silent *from time 0*
  (`g.gain.setValueAtTime(0.0001, 0)`) before the exponential ramp at the voice's
  strum slot — otherwise every voice leaks immediately and the strum collapses.
  `scripts/audio-sched.mjs` guards this.
- Note: Web Audio can't run under Node, so the smoke suite exercises no *audio* —
  but `scripts/audio-sched.mjs` stubs the Web Audio API to test the host-side
  voice graph, and sound changes are verified by ear in the browser. For deep
  debugging you can render the real graph offline: install `node-web-audio-api`
  in a temp dir, alias `globalThis.AudioContext` to an `OfflineAudioContext`
  subclass, import `dist/audio.js`, call `playVoicing`, then `startRendering()`
  and analyse/write a WAV. (This is how the leak above was found.)

## Conventions & gotchas

- TS: strict + `noUnusedLocals`. tsconfig uses `moduleResolution: "Bundler"` which is
  why import specifiers end in `.js` (they resolve to the `.ts` files; they must stay
  `.js` for the compiled ESM output + browser).
- Follow existing style: plain functions in small domain modules, DOM built with the
  `el(tag, class, text)` helper. Keep code comment-light (jsdoc-style doc block on the
  main exported function is the norm).
- `dist/` and `node_modules/` are gitignored. Build before running smoke/server.
- `npm test` is the verification gate — it exercises parse, naming, positions,
  standard + worst-case perf, plus 2-note dyad invariants. A separate throwaway
  property test (inline `node -e`) verified ~10k fingerings have zero violations
  (valid notes, full coverage, span ≤ limit).
- If behavior needs changing, it's usually in `fretboard.ts` (search) or `main.ts`
  (what's listed / card layout).

## Progress notes / debugging history

Timeline of the audio work (the "still sounds like one string" saga):

1. **First pass** — six `pluck-string` worklet nodes fired per voicing, but every
   string shared one identical pluck tone and everything rang in near-perfect sync.
   Result: it read as a single fused "plop".
2. **Stereo + rolls** — added per-string panning (`panning.spread`), strum roll
   (`strum.guitarMs`) and random ±timbre variation (`variation.*`). Better, but
   still pressed into one note.
3. **Root cause A: sustain & damping** — measured a single string's decay in
   headless Chrome: `string.sustain: 0.996` (per-sample loop gain) collapses a
   note in ~100 ms, and the fixed 0.5-averaging damping killed harmonics almost
   instantly. Fixed by making loop damping a configurable one-pole filter
   (`string.damping`, 0 = bright/long harmonics) and raising sustain to
   `0.99985`. A chord now rings properly; harmonics last.
4. **Root cause B: compressor squeeze** — the harsh output compressor was
   slamming the whole six-string attack at once. Relaxed to ratio 2.5 / -16 dB.
5. **Downstroke** — reversed the roll so the voicing strums **treble → bass**
   (top string first, like a real hand), spaced `strum.guitarMs` apart (120 ms)
   with hand-like ±`strum.jitterMs`. Added `variation.velocitySpread` so each
   string hits at slightly different force.
6. **Debug harness (keep!)**: `npm run debug` → open
   `/debug/audio-debug.html`. Auto-strums a few open chords and shows (a) the
   post-strum RMS envelope, (b) the exact scheduled voice log from
   `getAudioDebugEvents()` (proving *how many* voices launched and when — this
   is the ground truth for "is it one string or not"), and (c) the strongest
spectral peaks of the ring. `src/audio.ts` exposes `debugTap()` (pre-comp
    master tap) and `getAudioDebugEvents()`; both are tiny, no-op-until-called,
    and are intentionally permanent. The voice log now shows each note's
    `role` + `brightness/damping/sustain/pick` so systematic per-string identity
    is provable at a glance.
7. **Per-string identity + roles (the "smarter per-note sound")** — replaced the
   flat random timbre with `voices[]` (6 fixed string characters: wound/dark
   lows → plain/bright highs) and `roles.*` (root pitch class
   louder/darker/longer, color tones brighter/more articulate), plus a
   hand-shaped `strum.pattern` (`[0.9, 0.8, 0.8, 0.9, 1.1, 1.4]`: treble bursts
   out, wide final gap blooms into the bass). Random `variation.*` shrunk to a
   thin sliver so the systematic structure dominates. Direction agreed with the
   user first (String + role + strum, pronounced separation).
8. **Per-string pickup voicings + attack envelopes** — user still heard "one
   sound", so each `voices[s]` grew a real tonal identity beyond brightness:
   an `eq` (dark lowpass + warm body peak for wound strings, rising presence
   peaks 700→1800→3600 Hz for the plains — like guitar pickups) and an
   `attackMs` envelope (bass 11 ms thump → treble 2 ms snap). Verified for
   open C: brightness 0.38→1.00, damping 0.80→0.19, att 11→2 ms, eq
   LP1000/PK180 → PK3600. The strum speed also became a top-level UI input
   ("Strum speed (ms)", 0 = all at once) writing `cfg.strum.guitarMs` live.
9. **THE actual root cause of "one sound": the leaked volume gate.** An offline
   render (see the note in the Audio section) showed the rendered open C was at
   full level from sample 0 with *zero* onsets, even though the voice log
   scheduled 6 voices 0–613 ms apart. `startVoice` only called
   `g.gain.setValueAtTime(0.0001, start)`; a `GainNode`'s AudioParam defaults to
   **1.0**, and a worklet sounds the moment it's connected, so every voice
   leaked at full volume immediately and the strum collapsed — the timing was
   never wrong, it just wasn't audible. Fix: hold silence from time 0
   (`setValueAtTime(0.0001, 0)`) before the ramp at each slot. Envelope now
   starts at 0 and builds in steps (0→0.017→0.059→0.076→0.096). Guarded forever
   by `scripts/audio-sched.mjs` (verified it fails without the fix).

Verified: the offline-rendered open C now starts silent and rises in steps over
~650 ms (onsets detected at 60/140/260 ms, more as it builds), with each string
carrying its own EQ/attack/brightness. The lesson is that the voice log alone
can lie — a real render/measurement is the ground truth for anything about sound.

11. **Physical pluck (commuted excitation) — Lead A slice 1. Landed.** Replaced
    the identical white-noise burst every string used to seed the K–S loop with
    a *physical pluck*: the loop buffer is initialized to one period of the
    string's initial triangular displacement, kink at `pickPos` (fraction of
    string length from the bridge). The resonant harmonics come out as
    `sin(n·π·pickPos)/n²` — near-bridge picks are bright, near-nut are fat, and
    each string being plucked at its own spot (now `voices[s].pickPos`,
    0.75→0.3 low→high) makes the six voices timbrally distinct *by
    construction*, not via post-EQ. In-loop noise is gone; the only noise left
    is the existing pick scrape, which is what a real pick adds on top of the
    pitched onset. **Deferred:** the fractional-delay/allpass damping loop half
    of Lead A — the excitation was the bigger audible win; measure the new tail
    before touching the loop filter.
12. **Two-stage damping + allpass delay — Lead A slice 2. Landed.** The loop
    got its physical curve: the fractional part of the period is now a
    first-order allpass (pitch-exact at DC, and it sharpens high partials a
    touch — real string stiffness), and the loss is two cascaded one-poles
    (`damping` sets sustained brightness, new `decay` steepens the tail so
    wound lows burn their highs off fast while plain highs keep a sparkly
    ring). `voices[s].decay` 0.50→0.18 low→high. `audio-sched.mjs` now asserts
    each voice has a *distinct* tail decay and that the high strings' tails
    stay brighter than the lows'. Remaining Lead A: none — on to Lead B
    (ringing body/IR).
13. **Synthesized body IR — Lead B. Tried twice, reverted.** Fed every voice
    through a `ConvolverNode` whose buffer was a procedurally synthesized
    guitar-body impulse (`src/synth/body.ts`, modal damped sinusoids +
    attack tick, deterministic seeded phases). Verdict by ear both times:
    **super wobbly / beating** — clean in-the-box few-mode sines oscillate
    against each other ('going back and forth high and low too fast'), and a
    dense 20-mode irregular + seeded-phase + noise-tick redesign with
    `irLevel 0.5` was *worse*. Lesson: a handful of synthesized resonators
    can't fake a body's broadband mic-blend; the 'box' needs something with
    real spectral density (recorded IR, or body modes fed densely per-note
    rather than one shared convolution). Reverted to the pre-IR static body EQ
    (the sound the user approved). Revisit only as a *recorded* IR (ship a
    `.wav` asset), never synthetic sines. The static body EQ remains the
    correct current body.

9. **Piano register identity (landed on `dev-audio`, on pause; merged to `main`)** — gave piano
   keys the guitar treatment: `cfg.piano` low/high register profiles (dark
   felted bass → bright snappy treble) interpolated by MIDI in `registerParams`,
   root/color roles + bass-left→treble-right pan in `playNotes(midis, true)`.
   Committed (`41cf7e9`); user verdict after listening: **still reads as "one
   sound"**, and suspicions opened the bigger question below.

10. **The real complaint (pivot): it doesn't capture the instruments.**
    User: "it still only sounds like one sound… I don't think we are really
    capturing the sounds of the instruments." That reframes the goal away from
    "make voices visually separable in a debug log" toward "each pitch builds a
    plausible *guitar*, and a chord sounds like a real guitar being strummed."
    Since then: Lead A (physical string) and Lead C slice 1 are built and
    approved by ear; Lead B (synthesized body IR) failed by ear twice and was
    reverted. The remaining candidates follow below — discuss before building.

## Branches & the live site

The public Pages site deploys from `main` (see "Deployment" above). History:
audio/experimental work was once quarantined on `dev-audio` while `main` was
frozen, but all approved work (per-string identity, physical string core,
scrape separation, song mode) has since been merged into `main` and pushed.
Both `dev-audio` and `song-mode` remain as offline history only.

- `.github/workflows/pages.yml` only deploys on push to `main`. Anything
  committed to any other branch never touches the live site.
- Local dev loop (unchanged): `npm run build && node server.mjs` →
  `localhost:5173`; `npm test` as the gate. Audio experiments are tuned via
  `DEFAULT_CONFIG`, verified with the `/debug/audio-debug.html` harness.

## Backlog / ideas (discuss with the user before building)

- **Track drag-and-drop** — Phase 2 (moves) + builder palette + undo are
  LANDDED (`1374888`). Remaining: region resize (needs explicit durations
  in the model first) and delete-by-drag-off.
- **Export / import riffs** — download the notation (plain text vs JSON
  wrapping notation + pins + settings is an open call) and reload it later.
  Not started by design; note kept in `NOW.md`.
- **The sliced-kit pivot (IN FLIGHT — phase A landed, uncommitted).** See
  "progress 23" at the bottom of this file for the full write-up. In one line:
  the shipped smplr kits decode **all 88 notes (A0..C8, 2.6 MB) on every page
  load**, but the guitar can only sound **MIDI 40..88** at frets 0..24 — so
  over half the download + decode budget is notes the instrument can never
  play. Phase A is an offline extractor (`scripts/sf2-extract.mjs`) that
  compiles a high-quality open SoundFont (the plan named **MuseScore General**,
  steel-string preset) down to per-note WAVs at exact pitch with velocity
  brightness baked in. **Status: the extractor works and is verified against a
  synthetic bank, but it has NEVER been run on a real .sf2 — no bank is on
  this machine, and the preset/plan was never written down before the session
  that started it ended. Confirm the intent and get the bank before going
  further.** Open questions for the user: (a) is the motive size/load-time,
  source quality, or both? (b) which bank + which steel/nylon preset? (c) does
  smplr stay, or does the app play the pre-sliced buffers directly (a
  pre-sliced set needs no SF2 interpreter)?
- ~~**Smarter per-note sound inside a chord.**~~ **Done** — see progress entry 7:
  `voices[]` per-string character + `roles.*` (root vs color) + hand-shaped
  `strum.pattern`, agreed as "String + role + strum, pronounced separation"
  (now merged into `main`).
- **Chord-quality-specific behaviour** — the next level beyond roles: make the
  *quality* itself shape voicing (maj7 sparkly, minor dark, sus ambiguous,
  dim tense...). Not started — would be `roles` growing a quality axis. Build
  only after the user signs off on the current sound by ear.
- **Muted-string sound.** Right now a muted string (`fret: null` in a fingering)
  is silently skipped by `playVoicing`. On a real guitar a muted/palm-rested
  string still makes a percussive "thunk"/muted-string sound, and that texture
  is part of a chord's character. Idea: give muted strings a short, noise-heavy,
  pitchless (or heavily damped) percussive voice so fingerings sound more
  authentic — plausible as a new `mute` section in `DEFAULT_CONFIG` (level,
  length, brightness) with a per-note worklet param for "muted" mode. Discuss
  before building (how prominent it should be, and whether it's on by default).

### Guitar realism leads (from progress 10 — "capturing the instruments")

Discussed with the user (commit `41cf7e9`): whole team vs "one sound". The piano
register work is parked; guitar realism is the active thread. Candidate leads:

- **Physical string core (commuted synthesis).** **Done** — see progress 11–12.
  The loop is seeded with a position-dependent triangular pluck (`pickPos`,
  harmonics `sin(n·π·pickPos)/n²`), and the fractional-delay allpass + two-stage
  damping loop (`damping`/`decay`) gives partials a physical decay curve.
- **Body as ringing resonators.** **Done as a *recorded* IR — see progress 19.**
  The old shared body EQ is static — it shapes but never *rings*. A real
  guitar's top couples to the strings and resonates at fixed modes (monopole
  ~90–110 Hz, first ~200 Hz, treble peaks), which is most of "it sounds like a
box." The playback side is now a `ConvolverNode` fed by a real recorded IR:
   **(a)** synthesized sines were tried twice and beat/wobbled badly by ear —
   reverted (progress 13); **(b)** a *recorded* impulse (capture via the debug
   harness, `config.ir.level` for the wet mix, persisted to localStorage — the
   committed laptop-mic knock read as "staticy" when convolved and was removed)
  is worth it and is now the active body. Never synthesize the IR.
14. **Attacks separated from sample one — Lead C slice 1. Landed.** Before this,
    every string's pick scrape was the *same* first-differenced white noise,
    scaled by level only — the onsets all shared one texture. Now each string's
    scrape carries its own shape: a one-pole highpass whose cutoff is set by
    `voices[s].pickBright` (~350 Hz..9 kHz; wound lows scrape dark/plosive,
    plain highs thin/bright) and its own length `pickDecayMs` (4.5 ms lows →
    1.5 ms highs). The transient is noise highpassed as `x − lp`, decaying over
    `k²`. Onset separation is now *constructive*, not just post-loop EQ, and it
    tracks `pickPos` (near-nut = dark scrape, near-bridge = bright). Debug
    events carry `pickBright`/`pickDecayMs`; `audio-sched.mjs` asserts the six
    voices are distinct in both and that highs are brighter *and* shorter.
    **Remaining Lead C:** a pitched pre-ring "slap" (bandlimited transient
    before the triangle) and attack bloom (bright onset settling to the loop's
    brightness).
15. **String life: breathing loop + body thump — Slice 1 of "get away from
    computer-like". Landed, NEEDS EAR CHECK.** Two de-staticizers for the K–S
    loop in `pluck-worklet.ts`, knobs in `config.ts` (`life.*`, `thump.*`,
    `voices[s].thump`): (a) a slow amplitude + micro-pitch wobble — each note
    gets a random phase and a ±`life.hzSpread` rate so chord voices never bob in
    unison, strongest right after the pluck ("bloom", `life.bloomMs`) and
    settling to a steady lope; (b) a brief low-frequency "box hit" (`thump.hz`
    ~106 Hz, `thump.decayMs` ~90 ms) added to the string *output only* — never
    fed back into the loop, so it can't ring as a pitch. `audio-sched.mjs`
    asserts the wobble/thump are distinct per string and that wound lows shake
    the box harder. Motive: the biggest "computer-like" tell was the steady,
    machine-perfect sustained tone. Todonext: attack bloom (Lead C) then a
    ringing body, still not a machine tone.
16. **Measurement harness — Lead E slice 1. Landed.** The debug page
    (`/debug/audio-debug.html`) gained a real-guitar comparison: record a
    clean strum through the laptop mic (`getUserMedia`, all DSP processing off)
    or load a `.wav`/`.mp3`, then *Compare vs synth* renders the exact live
    voicing offline (`renderOfflineVoicing` — an `OfflineAudioContext` driving
    the same `scheduleGuitarVoicing`, no new scheduling code) and overlays both
    RMS envelopes as dB-below-peak curves, normalized to onset, with canned
    metrics: ms attack→peak, −20 dB and −40 dB decay times. That converts "the
    voices sound short/hollow" into "synth -20dB at 850ms vs recording 620ms,
    synth tail too long" — the numbers to tune `voices[].sustain/decay`,
    `life`, `thump` and `body` against. Recent additions: a per-open-string
    preset menu (E2/A2/D3/G3/B3/E4 single-string comparisons first, chords
    later), **Play reference** / **Play synth** buttons to A/B by ear, **crop
    sliders** (Start/End over a full-clip strip that shade the analysis window)
    so lead-in/tail noise can be cut out before measuring, and **Save stats** —
    a POST handler in `server.mjs` appends one JSON comparison record per click
    to the gitignored `debug/comparisons.json` (JSON-lines; the page reloads it
    as a compact history list of real-vs-synth attack/−20/−40 numbers). To
    support it `startVoice` became
    `scheduleVoice(context, graph, …)`, both the live graph and the renderer
    go through one `scheduleGuitarVoicing`, and `buildSharedGraph` widened to
    `BaseAudioContext`. Real-noise caveat: laptop mics roll off below ~100 Hz,
    so compare *shapes*, not the sub-bass.
  - **Harness refinements (drive the tuning, don't guess):** the **crop window
    IS the reference** — Start/End sliders over the full-clip strip shade the
    analysis window *and* rebuild what "Play reference" plays (so cutting lead-in
    silence before the strum is audible, not just plotted); stats, envelopes and
    saves all come from the crop. Recording holds up to **30 s** with a live
    seconds ticker so long sustain tails can be captured (earlier 8 s auto-stop
    was too short); the offline synth render runs up to 8 s (the synth is silent
    well before that anyway). **Save stats** grows the JSON record to carry
    everything needed to refine the sound later: a `configSnapshot()` of
    `DEFAULT_CONFIG` at render time (audio.ts now exports it — knob→sound blame
    is exact), crop/duration, attack/−20/−40, dB below peak at 1/2/5 s, absolute
    peak, and the full 10 ms dB-below-peak envelopes of both ref and synth.
  - **Campaign framing:** these comparison files are the raw material for the
    "capture the instruments" tuning — a saved disagreement ("synth -20 at 850 ms
    vs real 620 ms") is what tells you *which* knob to turn next. Envelope data
    also lets a future step re-plot old saves without re-recording.
17. **Measurement-driven sustain & ring — Lead E slice 2. Landed from the first
    saved E2 comparison.** The saved low-E record exposed a "computer-like"
    tell the ear had missed: the synth held ~flat (-2..-4 dB) for ~3.3 s then
    dropped off a cliff (~-150 dB by 5 s). The cliff was the **ring cutoff**:
    `ring.baseMs: 3400` set the worklet to self-stop the low E at exactly
    3.3 s, mid-tone. The flat part was the sustain knob: `voices[].sustain ≈
    0.9999` applies ~nothing per loop pass (the real decay came almost entirely
    from the clamping ring), so no string actually *decayed* — it just ran out
    of time. Fix, tuned in a Node sim of the exact worklet loop (per-string
    fundamental pass-loss × two one-pole damping stages), then verified: every
    string now decays past −50 dB before any cutoff:
    - `voices[].sustain` 0.99993/0.99989/0.99986/0.99983/0.99981/0.99979 →
      0.99433/0.99493/0.99592/0.99605/0.99667/0.99713 (bass lowest, treble
      highest — the *decay times* still lengthen low→high). E2: −20 dB @ 4.37 s
      (the recording measured 4.37 s), −40 @ 9.4 s; E4: −20 @ 2.3 s, −40 @ 4.7 s.
    - `ring.baseMs` 3400 → 12800 so the lows (slowest decay) are never chopped;
      highs die by real decay long before it. `string.sustain` (the plain,
      non-chord fallback) left at 0.99985 for now — not measured.
    Reminder from the harness lesson: this is ONE recorded string; a second
    E2 and an E4 measurement should confirm the numbers before tuning farther.
18. **Attack bloom — Lead C slice 2. Landed, NEEDS EAR CHECK.** The first saved
    bank (7 records: e2×2, a2, d3, g3, b3, e4) let us plot ref vs synth dB-below
    peak envelopes per open string. The tell: real strings shed their bright
    transient energy *fast* (trusted takes: highs sat −14..−28 dB at 1 s) while
    the synth sat on a flat plateau (−7..−11 across strings) — the same
    "computer flatness" the ring fix touched, but on the *onset* side. A Node
    sim of the worklet loop proved a pure damping/brightness glide barely
    moves level (the output taps the raw allpass, so the fundamental holds at
    `sustain` — brightness burns, level doesn't), so the bloom is two effects
    sharing one `e^(−t/τ)` envelope, τ = `bloom.ms` 420 ms:
    - **Brightness bloom** — the loop starts at `bloom.startDamp` (0.07: bright
      onset) and glides up to the string's sustained `damping`. Bloody well
      changes timbre; by itself almost no level change.
    - **Level settle** — `voices[s].bloom` adds early level that settles away:
      0.03/0.06/0.10/0.16/0.22/0.30 (E2→E4, highs deep, lows barely — the
      measured curve). Sim vs measured refs: E2 −4.2 vs −5.7, D3 −5.9 vs −5.0,
      G3 −8.2 vs −15.8, B3 −8.6 vs −14.1, E4 −11.1 vs −28.1 — lows match, highs
      close half+ the gap without nuking the level (the remaining E4 gap is
      likely mic-attack artifact; re-measure from a clean take). Gate: with
      `bloom` 0 (plain fallback dots, piano keys) the note stays exactly as
      before. `audio-sched.mjs` asserts distinct + monotonic bloom; debug
      events/log carry `bl`.
    Facts worth keeping: the bloom is *level*, not just brightness; the pooled
    take variance (E2B is fine to discard, A2 "−20 @ 720 ms" is an outlier) is
    why the strategy is "2 clean takes per string, same force, let it ring",
    not "trust the loudest take".
19. **Recorded body IR — Lead B, the real "box". Landed, NEEDS A RECORDING +
    EAR CHECK.** The static body EQ shapes but never *rings*, and the two
    synthetic IR attempts (progress 13) beat/wobbled badly by ear — the body
    only gets real by being *recorded*. The playback side is in: every string
    now runs through a `ConvolverNode` fed by a real impulse (`shared.ts`,
    `normalize: false`), stored as PCM + own sample rate so it's rebuilt on
    whatever context is playing. Capture is fully in the debug harness: the
    **Capture body IR** button records ~4 s, auto-finds the knock, trims around
    it and applies it in one click (or the fine path: record a knock on the top
    / muted-string pluck, crop to the knock, **Set crop as body IR**) → trimmed
    (−45 dB floor) → capped (`ir.maxMs` 1200) → peak-normalized (0.999) →
    applied live to the shared graph *and* persisted to localStorage
    (`guitar-thing.body-ir`, base64 WAV). `prewarm()` (exported) unlocks the
    audio context inside the capture gesture so the auto-strum is audible
    immediately. On app startup the IR is restored from localStorage only;
    there is NO shipped asset — the committed knock IR read as "staticy" when
    convolved, so without a stored capture the body is the plain EQ (bypass).
    Mix knob `config.ir.level` (default 0.5, live-writable
    via the harness "IR mix" slider / `setBodyIRLevel`). `renderOfflineVoicing`
    applies the IR too, so Compare-vs-synth renders the real body. **Do:**
    record a clean knock near the bridge, crop tight to the knock, play strings
    both dry and IR'd to find the level. If the IR is longer/noisier than the
    knock it colours every string like a lo-fi room mic — re-crop, don't tune
    the string.
20. **Sample playback — the real guitar. Landed, NEEDS THE 6-STRING RECORDING.**
    The user's goal is "it should sound like a guitar", and after the recorded
    body IR (progress 19) twice landed wrong by ear (the laptop-mic knock was
    staticky raw and muddy once smoothed — the waveform pinned full-scale for
    ~5 ms with a double pulse at 6.2/8.8 ms; a 2 kHz body-band lowpass rescued
    the modes but the *source* remains a poor impulse), the user chose to stop
    synthesizing and play recordings. Adds six open-string samples to the
    debug harness ("Sample playback": one button per string, pluck + ring +
    Stop) and a playback engine (`src/synth/samples.ts`): each capture is
    trimmed → resampled 24 kHz mono → capped to a pitch-tapered tail (low E
    ~9 s → high E ~3 s) → tail-faded → normalized. Mapping is **nearest
    recorded string in pitch** (`nearestSample`: |shift| ≤ `samples.maxShift`
    12, tie → same string), so a full six-string bank keeps every fret within
    ~±2–4 semitones — the whole fretboard from six recordings, no chipmunk.
    `scheduleSampleVoice` (audio.ts) plays each note via
    `AudioBufferSource` at `2^(shift/12)`, keeping the voice-level music
    identical to the synth (gain gate **silent from t=0** — the one-sound bug
    guard now covers samples too — treble-first strum, root/color roles, pan)
    but connecting straight to `graph.master` and **bypassing** the body EQ /
    body IR / room, because the recording already has body and room. Synth is
    the fallback when no sample is within range (or `setSamplesEnabled(false)`;
    partial banks mix both per-note). Piano + single fretboard dots unchanged.
    Persisted to localStorage (`guitar-thing.string-samples`), no shipped
    fallback bank.
    `scripts/audio-sched.mjs` now asserts six sample voices, silent-from-zero
    gates, strum spread, and that every shift maps a recorded open string to
    the target note. **Do:** record the six open strings cleanly (one click
    each), clear the leftover body IR, then ear-check a chord sample-vs-synth
    in the harness and the main app. **Lesson earned:** a laptop-mic *knock*
    is a poor IR; a clean *plucked string* is a much better source — samples
    move the capture from "impulse response" to "the note itself".
21. **smplr sampled guitar — the recording pivot. Landed + EAR-APPROVED.**
    The user recorded all six strings for progress 20, then verdicted the whole
    bank "just not sounding good" — the *source* was the bedroom laptop-mic
    recordings (AGC swell, mono, inconsistent takes), not the API. Per the
    user's explicit choice the app adopted **smplr** (`smplr@1.0.0`, the first
    runtime dependency): a purpose-built Web Audio sampler playing a real,
    consistent GM steel-guitar kit (MusyngKite `acoustic_guitar_steel`,
    self-hosted as `assets/guitar-steel-ogg.js`, ~2.6 MB, `MIDI.Soundfont` JS
    data format). Design: the kit text is parsed in a tiny `parseSoundfontJs`
    — anchored on the `MIDI.Soundfont.` marker then the first `=` after it (the
    same rule smplr's own `midiJsToJson` uses), slicing to the table's final
    `}`, with the MusyngKite trailing comma dropped before JSON.parse (a naive
    "slice between the file's FIRST `{` and last `}`" is WRONG — the preamble's
    `var MIDI = {};` starts with a `{` and throws immediately) — then each
    value's `data:...base64,` prefix is stripped before `atob`,
    and decoded into a shared `Map<noteName, AudioBuffer>` with a SINGLE
    `decodeAudioData` pass per note, per context (cached in a `decodeCache`
    WeakMap so an engine rebuild on the same context doesn't re-decode). The
    original per-Soundfont approach decoded the kit SIX times (528 OGG frames
    → a slow first load and a mid-decode first play that fell back to the
    synth); six per-string `Instrument` instances now share the one buffer
    map via `loadInstrument(soundfontToPreset(noteNames), buffers)`, and
    `ready` only gates routing once every string's instrument is loaded — a
    failed decode (Safari lacks ogg/vorbis) just skips that note (only
    successfully decoded notes become preset regions, matching smplr's own
    `decodeSoundfontFile`). **Gotcha that shipped (the kit NEVER played):
    the original single-decode `parseSoundfontJs` sliced from the file's FIRST
    `{`, which is the preamble's `var MIDI = {};` — JSON.parse threw
    "Unexpected non-whitespace character after JSON at position 2" and every
    page silently fell back to samples/synth for weeks. Symptom that found it:
    on the live site `__audio.status()` (put on `window` in `main.ts`) read
    `{ready: false, loading: false}` — engine null — and the console showed
    the parse SyntaxError at `parseSoundfontJs`. The "sounds great locally"
    imports were the *recorded-sample bank*, not the kit; and the pre-IR-cleanup
    "staticy" live complaints were the IR-convolved synth fallback. Fixed by
    anchoring on `MIDI.Soundfont.` + `=` and trimming the trailing comma
    (`d8c77a5`); `scripts/audio-sched.mjs` now regression-parses the REAL kit
    asset (88 notes, OggS magic) so it can never silently break again. A kit
    load failure also gets ONE bounded retry (`primeGuitarEngine(attempt)`),
    and a rejected `decodeKitOnce` clears itself from the cache so the retry
    fetches + decodes fresh instead of reusing the dead promise.
    The music survives engine swap untouched: `scheduleKitVoice` (audio.ts)
    hands the sampler `{note: fretted midi, velocity: roles-mapped}` at the
    same strum slot, the gate holds the one-sound guard (silent from t=0,
    ramp at slot — written at every play, so a rapid re-play of the same
    string re-arms it, documented), and each string gets a FIXED stereo seat
    (low E left → high E right) rather than the count-relative synth pan.
    `config.engine.mode` (`"smplr" | "samples" | "synth"`) selects the engine;
    `setEngineMode()` switches live and primes the kit; `getSmplrStatus()`
    feeds the harness's progress line; debug events gain `kind: "kit"` +
    `velocity`. The recorded bank and the K–S synth remain selectable and act
    as fallbacks (kit mid-decode → the play waits up to 8s via
    `awaitKitIfLoading`, then either rides the kit or falls back; not ready →
    samples if a bank exists, else synth). Offline render (harness Compare)
    builds its
    own engine sharing nothing but config when mode is smplr, and falls back to
    synth if the kit can't load offline. `scripts/audio-sched.mjs` stubs smplr
    via `globalThis.__SMPLR_FAKE__` (records `start()` calls — the real
    package would fetch/decode the kit under Node) and asserts: six kit voices,
    notes = fretted midis handed to the sampler, root/color velocities, fixed
    distinct pans (lows left), the kit's six gates silent from t=0, strum
    spread. The recorded-string bank became the second engine, not the target;
    the stored body IR should be cleared. **Ear-approved by the user on the
    live site (Sep 2026):** after the parse fix the kit plays real steel-guitar
    samples on every chord — `__audio.status()` reads `ready: true` and debug
    events carry `kind: "kit"`. The same fix changed the LOCAL sound: `npm
    start` now plays the kit too (previously the approved local sound was the
    recorded-sample bank). To A/B, use the "Guitar engine" row in
    `/debug/audio-debug.html` (smplr vs samples vs synth on chord + single
    strings).
22. **Classical-nylon kit — a second real guitar (kit switch). Landed.**
    Added a second self-hosted kit (`assets/guitar-nylon-ogg.js`, MusyngKite
    `acoustic_guitar_nylon`, ~2.1 MB, same `MIDI.Soundfont` format) and a
    steel ↔ nylon switch. `config.engine` grew `kit: "steel" | "nylon"` +
    `kits: Record<...>` (replacing the single `kitUrl`; the engine resolves
    `kits[kit]`), and `audio.ts` exports `getGuitarKit()`/`setGuitarKit(name)`.
    Switching rebuilds the live engine: the existing engine is `dispose()`d
    (now also disconnects its six gates so the dead kit stops feeding the
    master bus), the kit is nulled and re-primed. The decode cache is now keyed
    per (context, kit URL) — each kit decodes at most once per context, so
    steel→nylon→steel re-decodes only nylon. The choice persists to
    localStorage (`guitar-thing.guitar-kit`) and is restored synchronously in
    `ensure()` BEFORE the page-load prime, so the next session pre-loads the
    last kit. UI: a "Guitar sample" toggle button in the main page's guitar
    block (shows the ACTIVE kit, click to flip); the debug harness got a
    steel/nylon radio row and its status line names the kit. The steel kit
    stays the default. `scripts/audio-sched.mjs` regression-parses BOTH kits
    (88 notes + OggS each) and asserts the switch decodes the new kit once and
    reuses the cache when flipping back. **Do:** A/B steel vs nylon on chord +
    single strings in the harness and the main page.
     The kit gain/attack/velocity knobs live in `config.engine`.
23. **The sliced-kit pivot — Phase A (the SF2 extractor). Code landed,
    UNCOMMITTED; never run on a real bank.** The steel and nylon kits are
    approved and shipped, but both are a whole 88-note GM kit (A0..C8, 2.6 MB
    steel / 2.1 MB nylon) downloaded and `decodeAudioData`-decoded in full on
    **every page load** — `main.ts` calls `preloadGuitarEngine()` on
    `DOMContentLoaded`. The guitar is capped at 24 frets (`index.html`), so in
    standard tuning it can only ever sound **MIDI 40..88 = 49 of those 88
    notes**. Over half the bytes and the decode work are for pitches the
    instrument cannot produce. The idea: stop shipping a full kit, and
    *compile* a purpose-built one offline out of a high-quality open
    SoundFont — covering only the reachable range, already resampled to exact
    pitch, with the velocity→brightness response baked into a few static
    layers (a sliced WAV cannot evaluate SF2 modulators at runtime, so the
    extractor's job is to bake them). This is the same "consistency of the
    source" lesson as progress 20→21, sourced from a studio library rather
    than a laptop mic. `scripts/sf2-extract.mjs` is that offline tool
    (Node-only, never imported by the app, output to the gitignored
    `scratch/`).
    **What the extractor does:** reads the RIFF/sdta/pdta chunks, resolves
    preset zones (whose `sampleID` names an *instrument*) × instrument zones
    (whose `sampleID` names a *sample*) into playable regions with merged
    generator sets, picks the region covering each (key, velocity), and
    renders a one-shot mono WAV resampled to the exact target pitch, once per
    velocity layer. The DSP (`resampleLinear` / `lowpassOnePole` /
    `attackFade` / `normalizePeak` / `encodeWavMono`) is **imported from the
    app's compiled `dist/synth/ir.js`** rather than reimplemented, so the baked
    filter is provably the same code the app uses; run `npm run build` first.
    A one-shot ends at the sample's **loop end** (the natural "one strum"
    length), with a 2 ms attack fade and a 12 ms tail fade.
    **SF2 gotchas that each cost real debugging time (all fixed, all silent
    when wrong — every one produced a plausible-looking wrong answer):**
    - A top-level LIST chunk's id is always `"LIST"`; the type (`pdta`,
      `sdta`) is the 4 bytes *inside* it. Matching `c.id === "pdta"` never
      fires and the bank reports "no pdta LIST". Relatedly, the sub-chunk
      walk must start at `listStart + 4` (past the type field), not at
      `listStart` — otherwise it reads `"pdta"` as a sub-chunk id and the
      whole list parses as garbage. And `sdta`'s sub-chunks must be
      enumerated too, or `smpl` is never set ("no smpl chunk").
    - `wBagNdx` is an entry's **first** bag, and the entry owns every bag up
      to the **next entry's** first bag (the trailing EOP/EOI record marks the
      end of the table). Bounding the walk with `bag + 1` stops at the entry's
      *second* bag and silently drops most of its zones.
    - A zone's `startAddrs`/`endAddrs` are **relative to the sample header's
      `dwStart`**, while the header's loop points are absolute `smpl` offsets.
      Treating them as the same frame of reference empties every zone that
      redefines its bounds. Those two generators are also **unsigned** (they
      are 16-bit frame offsets, so a bank cannot address past 65535 frames via
      them) while every other generator is signed — read a 44100-frame end as
      signed and you get a negative offset.
    - `buf` must stay a Node `Buffer`: the record readers index it (like a
      `Uint8Array`) *and* call `readInt16LE`/`readInt8`, which only exist on
      `Buffer`. Passing `.buffer` (an `ArrayBuffer`) reads `undefined` and
      reports "not a RIFF file" on a perfectly good bank.
    - `this.readPhdr`/`this.readShdr` passed as bare method references lose
      `this`, so their `this.cstr(...)` call throws.
    **Verified** against a synthetic bank built to exercise exactly these
    paths (velocity-split zones, a zone-defined sub-range, a global zone, a
    partial range): zone selection picks the right sample per velocity, a
    relative zone range yields the right length, and pitch is exact — the six
    open strings come out at 1.44 s (E2) → 0.36 s (E4), exactly the 24-semitone
    4× ratio. The baked brightness is a *gentle* tilt, as a one-pole should
    be: the quiet layer's 2nd partial comes out −8 dB down, matching
    `1/sqrt(1+(523/256)²)` for the 256 Hz cutoff the modulator computes.
    **Still to do:** acquire a bank (none is on this machine), find the steel
    and nylon preset numbers, audition the six-note slice by ear, then widen
    to the full 40..88 range. Decide whether smplr stays at all — a pre-sliced
    WAV set has no SF2 left to interpret, so `Instrument`/`Soundfont` may be
    replaceable by direct `AudioBufferSourceNode` playback.
- **Attack/transient redesign.** Slices 1–2 landed — see progress 14 and 18:
  each string's scrape carries its own brightness (`pickBright`) and length
  (`pickDecayMs`), and the onset now "blooms" (bright + touch louder) then
  settles into the sustained tone (`bloom`/`bloom.startDamp`). Remaining: a
  *pitched* pre-ring "slap" (a bandlimited transient before the triangle, so
  the attack carries the string's own harmonic color).
- **Spatial virtualization.** Current `panning.spread` is a plain stereo pan.
  Placing each string at its own point on a modeled soundboard/PannerNode with
  per-string distance/delay + early reflections would make voices feel like they
  occupy different places in a room rather than one speaker. Real guitars are
  mostly mono *captured*, though — this helps perceived separation more than
  realism, and must not fight the strum.
- **Measurement-driven tuning.** Progress 16 landed the tooling: the debug
  harness now records/loads a real guitar clip and overlays the offline-rendered
  synth's envelope/decay (attack→peak, −20/−40 dB times) so you can tune the
  tails and attacks against an actual recording with numbers. The old lesson
  ("the voice log can lie") applies to the *timbre* too: render offline and
  compare, don't just adjust by ear.
- **Framing check (worth raising before any of the above):** a real strummed
  chord *is* one instrument, captured together — so the target might be "a
  believable recorded guitar chord," not "six separable instruments." That
  determines whether separation or spectral realism wins; the user's phrasing
  ("capturing the sounds of the instruments") points at the former.