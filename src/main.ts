import { stopAudio, playNotes, playVoicing, preloadGuitarEngine, getSmplrStatus, getAudioDebugEvents, getGuitarKit, setGuitarKit, type GuitarKitName } from "./audio.js";
import { DEFAULT_CONFIG } from "./synth/config.js";
import { findFingerings, type Fingering } from "./fretboard.js";

/** How many fingerings/voicings to show before "show all". */
const INITIAL_SHOW = 6;

/**
 * Score a fingering for playability — lower is better. A human has four fingers,
 * open strings are free, and a high barre is harder than a low one.
 */
function playabilityScore(frets: (number | null)[]): number {
  let score = 0;
  const fretted = frets.filter((f): f is number => f !== null);
  const muted = frets.filter((f) => f === null).length;

  // Muted strings: each one is a cost (you have to avoid ringing it).
  score += muted * 2;

  // More than 4 fretted strings means a barre or stretch — penalize.
  if (fretted.length > 4) score += (fretted.length - 4) * 3;

  // Open strings are free and ring clearly — bonus.
  const openCount = fretted.filter((f) => f === 0).length;
  score -= openCount * 1.5;

  // Barre detection: same fret on 3+ strings.
  const fretCounts = new Map<number, number>();
  for (const f of fretted) fretCounts.set(f, (fretCounts.get(f) ?? 0) + 1);
  for (const count of fretCounts.values()) {
    if (count >= 3) score += 2; // barre shape
  }

  // Position: lower on the neck is generally easier.
  const minFret = Math.min(...fretted.filter((f) => f > 0), 0);
  score += minFret * 0.3;

  return score;
}

/** Sort fingerings by playability (best first). */
function rankFingerings(fingerings: Fingering[]): Fingering[] {
  return [...fingerings].sort((a, b) => playabilityScore(a.frets) - playabilityScore(b.frets));
}

/** The chord root's pitch class (0..11) for a set of selected pitch classes,
 *  derived from the identified chord name; null when the set isn't a known
 *  chord (a raw slash chord etc.). */
function chordRootPitchClass(pitchClasses: number[]): number | null {
  try {
    return parseChord(chordName(pitchClasses).primary).root;
  } catch {
    return null;
  }
}
import { findPianoVoicings, type PianoVoicing } from "./piano.js";
import { colorFor, el, renderChordDiagram, renderPiano, renderPianoVoicing, renderPositions } from "./render.js";
import {
  chordName,
  midiName,
  noteLabels,
  noteName,
  parseChord,
  parseStringMidi,
  TUNINGS,
  type ParsedChord,
} from "./theory.js";
import {
  parseProgression,
  planChordLabel,
  planGuitarSong,
  planPianoSong,
  type GuitarSongChord,
  type PianoSongChord,
} from "./song.js";

const DEFAULT_PCS = new Set([0, 4, 7]); // C E G

/** Narrow the per-chord union by which plan kind produced it. */
function isPianoChord(chord: GuitarSongChord | PianoSongChord): chord is PianoSongChord {
  return "voicing" in chord;
}

document.addEventListener("DOMContentLoaded", () => {
  // Console ground truth for what the page actually plays: `__audio.status()`
  // (kit ready/loading) and `__audio.debug()` (the last voices: kind, midi,
  // role, time). Permanent, like `getAudioDebugEvents` in audio.ts.
  (globalThis as { __audio?: unknown }).__audio = {
    status: getSmplrStatus,
    debug: getAudioDebugEvents,
  };
  // Start the audio graph + smplr kit fetch/decode right away (no gesture
  // needed: the context is created suspended) so the FIRST voicing click
  // already plays the real guitar kit instead of the samples/synth fallback
  // that lazily-built engines cause on the first play.
  if (DEFAULT_CONFIG.engine.mode === "smplr") preloadGuitarEngine();
  const noteGrid = document.getElementById("note-grid") as HTMLDivElement;
  const notePicker = document.getElementById("note-picker") as HTMLDivElement;
  const modeSelect = document.getElementById("mode") as HTMLSelectElement;
  const descChord = document.getElementById("desc-chord") as HTMLParagraphElement;
  const descSong = document.getElementById("desc-song") as HTMLParagraphElement;
  const songOnly = document.getElementById("song-only") as HTMLDivElement;
  const progressionInput = document.getElementById("progression") as HTMLInputElement;
  const gapInput = document.getElementById("gap") as HTMLInputElement;
  const instrumentSelect = document.getElementById("instrument") as HTMLSelectElement;
  const guitarOnly = document.getElementById("guitar-only") as HTMLDivElement;
  const pianoOnly = document.getElementById("piano-only") as HTMLDivElement;
  const tuningSelect = document.getElementById("tuning") as HTMLSelectElement;
  const fretsInput = document.getElementById("frets") as HTMLInputElement;
  const stringsUsedMinInput = document.getElementById("strings-used-min") as HTMLInputElement;
  const stringsUsedMaxInput = document.getElementById("strings-used-max") as HTMLInputElement;
  const rootBassInput = document.getElementById("root-bass") as HTMLInputElement;
  const strumInput = document.getElementById("strum") as HTMLInputElement;
  const kitButton = document.getElementById("kit") as HTMLButtonElement;
  const pianoLowInput = document.getElementById("piano-low") as HTMLInputElement;
  const pianoHighInput = document.getElementById("piano-high") as HTMLInputElement;
  const keySizeInput = document.getElementById("key-size") as HTMLInputElement;
  const spanInput = document.getElementById("span") as HTMLInputElement;
  const spanLabel = document.getElementById("span-label") as HTMLLabelElement;
  const capInput = document.getElementById("cap") as HTMLInputElement;
  const capLabel = document.getElementById("cap-label") as HTMLLabelElement;
  const form = document.getElementById("form") as HTMLFormElement;
  const error = document.getElementById("error") as HTMLParagraphElement;
  const legend = document.getElementById("legend") as HTMLDivElement;
  const posSection = document.getElementById("positions") as HTMLElement;
  const posBoard = document.getElementById("positions-board") as HTMLDivElement;
  const chordList = document.getElementById("chord-list") as HTMLDivElement;
  const chordSummary = document.getElementById("chord-summary") as HTMLSpanElement;
  const songActions = document.getElementById("song-actions") as HTMLSpanElement;
  const positionsTitle = document.getElementById("positions-title") as HTMLElement;
  const chordsTitle = document.getElementById("chords-title") as HTMLElement;
  const customTuning = document.getElementById("custom-tuning") as HTMLDetailsElement;
  const customStrings = Array.from(customTuning.querySelectorAll("input")) as HTMLInputElement[];
  const selectedPitchClasses = new Set<number>(DEFAULT_PCS);
  const noteButtons: HTMLButtonElement[] = [];

  const refreshNoteButtons = () => {
    for (let pitchClass = 0; pitchClass < noteButtons.length; pitchClass++) {
      const button = noteButtons[pitchClass];
      const on = selectedPitchClasses.has(pitchClass);
      button.classList.toggle("selected", on);
      button.style.background = on ? colorFor(pitchClass) : "";
      button.setAttribute("aria-pressed", String(on));
    }
  };

  for (let pitchClass = 0; pitchClass < 12; pitchClass++) {
    const button = document.createElement("button");
    button.type = "button";
    button.className = "note-btn";
    button.textContent = noteLabels(pitchClass);
    button.title = noteLabels(pitchClass);
    button.addEventListener("click", () => {
      if (selectedPitchClasses.has(pitchClass)) selectedPitchClasses.delete(pitchClass);
      else selectedPitchClasses.add(pitchClass);
      refreshNoteButtons();
      run();
    });
    noteButtons.push(button);
    noteGrid.appendChild(button);
  }
  refreshNoteButtons();

  for (const tuning of TUNINGS) {
    const option = document.createElement("option");
    option.value = tuning.id;
    option.textContent = tuning.label;
    tuningSelect.appendChild(option);
  }

  tuningSelect.addEventListener("change", () => {
    customTuning.hidden = tuningSelect.value !== "custom";
  });

  const SPAN_DEFAULTS: Record<string, number> = { guitar: 5, piano: 12 };
  const spans: Record<string, number> = { ...SPAN_DEFAULTS };

  const saveSpan = (mode: string) => {
    const value = parseInt(spanInput.value, 10);
    if (Number.isFinite(value)) spans[mode] = Math.min(24, Math.max(1, value));
  };

  let currentInstrument = instrumentSelect.value;

  const applyInstrumentVisibility = () => {
    const mode = instrumentSelect.value;
    guitarOnly.hidden = mode !== "guitar";
    pianoOnly.hidden = mode !== "piano";
    spanLabel.textContent = mode === "piano" ? "Max span (keys)" : "Max span (frets)";
    spanInput.value = String(spans[mode] ?? SPAN_DEFAULTS[mode]);
  };

  instrumentSelect.addEventListener("change", () => {
    saveSpan(currentInstrument);
    currentInstrument = instrumentSelect.value;
    applyInstrumentVisibility();
    run();
  }, { passive: false });

  keySizeInput.addEventListener("change", () => run());

  // Top-level strum speed: lives on the shared config object so `playVoicing`
  // picks it up on the next click. 0 = all strings strike together.
  const applyStrum = () => {
    const ms = parseInt(strumInput.value, 10);
    if (Number.isFinite(ms)) DEFAULT_CONFIG.strum.guitarMs = Math.min(400, Math.max(0, ms));
  };
  strumInput.addEventListener("input", applyStrum);
  strumInput.addEventListener("change", applyStrum);

  // Sampled-guitar kit toggle (progress 22): steel-string acoustic ↔ classical
  // nylon. The button shows the ACTIVE kit; clicking rebuilds the smplr engine
  // with the other one. The label is set after `preloadGuitarEngine` above so a
  // persisted choice from a previous session is reflected.
  const KIT_NAMES: Record<GuitarKitName, string> = {
    steel: "Steel-string acoustic",
    nylon: "Classical nylon",
  };
  let guitarKit = getGuitarKit();
  const refreshKitButton = () => {
    const other: GuitarKitName = guitarKit === "steel" ? "nylon" : "steel";
    kitButton.textContent = KIT_NAMES[guitarKit];
    kitButton.title = `Sampled guitar kit: ${KIT_NAMES[guitarKit].toLowerCase()}. Click to switch to ${KIT_NAMES[other].toLowerCase()}.`;
  };
  kitButton.addEventListener("click", () => {
    guitarKit = guitarKit === "steel" ? "nylon" : "steel";
    setGuitarKit(guitarKit);
    refreshKitButton();
  });
  refreshKitButton();

  const getTuning = (): number[] => {
    const tuning = TUNINGS.find((x) => x.id === tuningSelect.value)!;
    if (tuning.id !== "custom") return tuning.midi;
    return customStrings.map((input, i) => parseStringMidi(input.value, i));
  };

  const setError = (msg: string | null) => {
    error.hidden = msg === null;
    error.textContent = msg ?? "";
  };

  function renderLegend(pitchClasses: number[]) {
    legend.replaceChildren();
    for (const pitchClass of pitchClasses) {
      const item = el("span", "legend-item");
      const swatch = el("span", "legend-swatch");
      swatch.style.background = colorFor(pitchClass);
      item.appendChild(swatch);
      item.appendChild(el("span", "", noteName(pitchClass)));
      legend.appendChild(item);
    }
  }

  function renderChordCard(
    chordPitchClasses: number[],
    fingerings: Fingering[],
    truncated: boolean,
    tuning: number[],
  ): HTMLElement {
    const card = el("div", "chord-card");
    const name = chordName(chordPitchClasses);
    const heading = el("h3", "", name.primary);
    if (name.alternatives.length > 0) {
      heading.appendChild(el("span", "muted", `  · also ${name.alternatives.join(", ")}`));
    }
    card.appendChild(heading);
    card.appendChild(
      el("div", "chord-notes", `${chordPitchClasses.map(noteName).join(" ")}  (${chordPitchClasses.length} notes)`),
    );

    if (fingerings.length === 0) {
      card.appendChild(el("div", "chord-count", "no fingerings within the chosen fret span"));
      return card;
    }

    const ranked = rankFingerings(fingerings);
    const showAll = ranked.length <= INITIAL_SHOW;
    const shown = showAll ? ranked : ranked.slice(0, INITIAL_SHOW);
    const countText = `${fingerings.length} fingering${fingerings.length === 1 ? "" : "s"}${truncated ? " (truncated)" : ""}`;
    card.appendChild(el("div", "chord-count", countText));

    const grid = el("div", "diagrams");
    for (let i = 0; i < shown.length; i++) {
      grid.appendChild(renderChordDiagram(shown[i], tuning, noteName, i + 1));
    }
    card.appendChild(grid);

    if (!showAll) {
      const toggle = el("button", "show-all", "show all") as HTMLButtonElement;
      toggle.type = "button";
      toggle.addEventListener("click", () => {
        const isOpen = toggle.dataset.open === "1";
        if (isOpen) {
          // Collapse back to the top INITIAL_SHOW.
          grid.replaceChildren();
          for (let i = 0; i < INITIAL_SHOW; i++) {
            grid.appendChild(renderChordDiagram(ranked[i], tuning, noteName, i + 1));
          }
          toggle.textContent = "show all";
          toggle.dataset.open = "0";
        } else {
          grid.replaceChildren();
          for (let i = 0; i < ranked.length; i++) {
            grid.appendChild(renderChordDiagram(ranked[i], tuning, noteName, i + 1));
          }
          toggle.textContent = `show less (${INITIAL_SHOW})`;
          toggle.dataset.open = "1";
        }
      });
      card.appendChild(toggle);
    }

    return card;
  }

  function renderPianoCard(
    chordPitchClasses: number[],
    voicings: PianoVoicing[],
    truncated: boolean,
  ): HTMLElement {
    const card = el("div", "chord-card");
    const name = chordName(chordPitchClasses);
    const heading = el("h3", "", name.primary);
    if (name.alternatives.length > 0) {
      heading.appendChild(el("span", "muted", `  · also ${name.alternatives.join(", ")}`));
    }
    card.appendChild(heading);
    card.appendChild(
      el("div", "chord-notes", `${chordPitchClasses.map(noteName).join(" ")}  (${chordPitchClasses.length} notes)`),
    );

    if (voicings.length === 0) {
      card.appendChild(el("div", "chord-count", "no voicings within the chosen reach"));
      return card;
    }

    const grid = el("div", "diagrams");
    for (let i = 0; i < voicings.length; i++) {
      grid.appendChild(renderPianoVoicing(voicings[i].keys, noteName, i + 1));
    }
    card.appendChild(
      el("div", "chord-count", `${voicings.length} voicing${voicings.length === 1 ? "" : "s"}${truncated ? " (truncated)" : ""}`),
    );
    card.appendChild(grid);
    return card;
  }

  const applyKeySize = () => {
    const size = Math.min(6, Math.max(1.5, parseFloat(keySizeInput.value) || 3));
    document.documentElement.style.setProperty("--key-w", `${size}rem`);
  };

  // Whole-song playback: queue each chord's voicing `gapMs` apart.
  let songTimers: number[] = [];
  const cancelSong = () => {
    for (const timer of songTimers) clearTimeout(timer);
    songTimers = [];
    stopAudio();
  };

  interface Params {
    pitchClasses: number[];
    span: number;
    cap: number;
    tuning: number[];
    fretCount: number;
    stringsUsedMin: number;
    stringsUsedMax: number;
    pianoLow: number;
    pianoHigh: number;
    rootBass: boolean;
  }

  function readParams(): Params {
    const span = Math.min(24, Math.max(1, parseInt(spanInput.value, 10) || SPAN_DEFAULTS[instrumentSelect.value]));
    const cap = Math.max(1, parseInt(capInput.value, 10) || 500);
    const pitchClasses = [...selectedPitchClasses].sort((a, b) => a - b);
    if (instrumentSelect.value === "piano") {
      const pianoLow = Math.min(108, Math.max(21, parseInt(pianoLowInput.value, 10) || 48));
      const pianoHigh = Math.min(108, Math.max(21, parseInt(pianoHighInput.value, 10) || 84));
      if (pianoLow >= pianoHigh) throw new Error("Lowest key must be below the highest key.");
      return { pitchClasses, span, cap, tuning: TUNINGS[0].midi, fretCount: 15, stringsUsedMin: 4, stringsUsedMax: 6, pianoLow, pianoHigh, rootBass: rootBassInput.checked };
    }
    const stringsUsedMin = Math.min(6, Math.max(2, parseInt(stringsUsedMinInput.value, 10) || 4));
    const stringsUsedMax = Math.min(6, Math.max(stringsUsedMin, parseInt(stringsUsedMaxInput.value, 10) || 6));
    return {
      pitchClasses,
      span,
      cap,
      tuning: getTuning(),
      fretCount: Math.min(24, Math.max(7, parseInt(fretsInput.value, 10) || 15)),
      stringsUsedMin,
      stringsUsedMax,
      pianoLow: 48,
      pianoHigh: 84,
      rootBass: rootBassInput.checked,
    };
  }

  const round1 = (n: number) => Math.round(n * 10) / 10;

  function runSong(params: Params) {
    chordsTitle.textContent = "Song arrangement";

    let progression: ParsedChord[];
    let gapMs: number;
    try {
      progression = parseProgression(progressionInput.value);
      gapMs = Math.min(10000, Math.max(200, parseInt(gapInput.value, 10) || 1500));
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
      return;
    }

    const plan = instrumentSelect.value === "piano"
      ? planPianoSong(progression, params.pianoLow, params.pianoHigh, params.span, params.cap)
      : planGuitarSong(progression, params.tuning, params.fretCount, params.span, params.cap);
    if (!plan) {
      chordSummary.textContent = "(a chord has no voicing within the chosen span/reach)";
      return;
    }

    chordSummary.textContent =
      `· ${plan.chords.length} chord${plan.chords.length === 1 ? "" : "s"} · ` +
      `total move ${round1(plan.totalMove)}` +
      (plan.truncated ? " (per-chord candidates capped)" : "");

    songActions.replaceChildren();
    const playAll = el("button", "song-play", "Play arrangement ▶");
    playAll.title = "Strums every chord in sequence, one per chord-gap period";
    playAll.addEventListener("click", () => {
      cancelSong();
      if (plan.kind === "piano") {
        plan.chords.forEach((chord, index) => {
          songTimers.push(setTimeout(() => playNotes(chord.voicing.keys, true), index * gapMs));
        });
      } else {
        plan.chords.forEach((chord, index) => {
          songTimers.push(setTimeout(() => playVoicing(chord.fingering.frets, params.tuning), index * gapMs));
        });
      }
    });
    songActions.appendChild(playAll);

    const nameOf = noteName;
    plan.chords.forEach((chord, index) => {
      const card = el("div", "chord-card song-card");
      const heading = el("h3", "", planChordLabel(chord.chord));
      if (chord.chord.bass !== null) heading.appendChild(el("span", "muted", `  · ${noteName(chord.chord.bass)} bass`));
      card.appendChild(heading);

      const grid = el("div", "diagrams");
      const bits: string[] = [];
      if (isPianoChord(chord)) {
        grid.appendChild(renderPianoVoicing(chord.voicing.keys, nameOf, index + 1, { held: chord.held }));
        if (index > 0) {
          bits.push(`move ${round1(chord.move)}`);
          if (chord.held.length > 0) bits.push(`hold ${chord.held.map(midiName).join(" ")}`);
        }
      } else {
        const heldStrings = new Array<boolean>(params.tuning.length).fill(false);
        for (const stringIndex of chord.held) heldStrings[stringIndex] = true;
        grid.appendChild(renderChordDiagram(chord.fingering, params.tuning, nameOf, index + 1, { held: heldStrings }));
        if (index > 0) {
          bits.push(`move ${round1(chord.move)}`);
          if (chord.held.length > 0) {
            bits.push(`hold string${chord.held.length > 1 ? "s" : ""} ${chord.held.map((s) => s + 1).join(", ")}`);
          }
        }
      }
      card.appendChild(grid);

      if (chord.chord.bass !== null && !chord.bassMatches) {
        bits.push(index === 0 ? "lowest note misses the written bass" : "lowest note ≠ bass");
      }

      const moveLine = el("div", "song-move");
      moveLine.textContent = index === 0 ? `start here${bits.length ? ` · ${bits.join(" · ")}` : ""}` : bits.join(" · ");
      card.appendChild(moveLine);
      chordList.appendChild(card);
    });
  }

  function run() {
    setError(null);
    cancelSong();
    chordList.replaceChildren();
    chordSummary.textContent = "";
    songActions.replaceChildren();
    applyKeySize();

    const isPiano = instrumentSelect.value === "piano";
    const isSong = modeSelect.value === "song";
    notePicker.hidden = isSong;
    songOnly.hidden = !isSong;
    posSection.hidden = isSong;
    descChord.hidden = isSong;
    descSong.hidden = !isSong;
    capLabel.textContent = isSong ? "Max shapes / chord" : "Max results / chord";
    positionsTitle.textContent = isPiano ? "Keyboard positions" : "Fretboard positions";
    chordsTitle.textContent = isSong ? "Song arrangement" : isPiano ? "Chord voicings" : "Chord fingerings";

    let params: Params;
    try {
      params = readParams();
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
      return;
    }

    if (isSong) {
      runSong(params);
      return;
    }

    const nameOf = noteName;
    legend.replaceChildren();
    renderLegend(params.pitchClasses);

    if (params.pitchClasses.length < 2) {
      // Still show positions for 0/1 notes; only chord voicings need 2+.
      if (isPiano) {
        posBoard.replaceChildren(renderPiano(params.pianoLow, params.pianoHigh, params.pitchClasses, nameOf));
      } else {
        posBoard.replaceChildren(renderPositions(params.tuning, params.pitchClasses, params.fretCount, nameOf));
      }
      chordSummary.textContent = "(need at least 2 notes for chords)";
      return;
    }

    if (isPiano) {
      posBoard.replaceChildren(renderPiano(params.pianoLow, params.pianoHigh, params.pitchClasses, nameOf));
      const { voicings, truncated } = findPianoVoicings(params.pitchClasses, params.pianoLow, params.pianoHigh, params.span, params.cap);
      const chordRootPc = chordRootPitchClass(params.pitchClasses);
      const finalVoicings =
        params.rootBass && chordRootPc !== null
          ? voicings.filter((v) => Math.min(...v.keys) % 12 === chordRootPc)
          : [...voicings];
      // Fullness first: always, whether or not the root-bass filter is on.
      // Array.sort is stable, so ties keep the piano-voicing find-up order.
      finalVoicings.sort((a, b) => b.keys.length - a.keys.length);
      chordList.appendChild(renderPianoCard(params.pitchClasses, finalVoicings, truncated));
      chordSummary.textContent = `· ${finalVoicings.length} voicing${finalVoicings.length === 1 ? "" : "s"} for ${chordName(params.pitchClasses).primary}${params.rootBass ? " · root in bass" : ""}`;
      return;
    }

    posBoard.replaceChildren(renderPositions(params.tuning, params.pitchClasses, params.fretCount, nameOf));

    // Chord list: every provided note must be in the chord voicing.
    const { fingerings: allFingerings, truncated } = findFingerings(params.pitchClasses, params.tuning, params.fretCount, params.span, params.cap);
    const chordRootPc = chordRootPitchClass(params.pitchClasses);
    const filtered = allFingerings.filter((f) => {
      const used = f.frets.filter((fr) => fr !== null).length;
      if (used < params.stringsUsedMin || used > params.stringsUsedMax) return false;
      if (params.rootBass && chordRootPc !== null) {
        let s = 0;
        while (s < f.frets.length && f.frets[s] === null) s++;
        if (s < f.frets.length) {
          const bassPc = (params.tuning[s] + f.frets[s]!) % 12;
          if (bassPc !== chordRootPc) return false;
        }
      }
      return true;
    });
    const isFiltered = params.stringsUsedMin > 2 || params.stringsUsedMax < 6 || params.rootBass;
    const extraLabel = params.rootBass ? " · root in bass" : "";
    // Fullness first: always, whether or not root-bass is on. Stable sort,
    // so ties keep the playability ranking from rankFingerings underneath.
    filtered.sort(
      (a, b) =>
        b.frets.filter((fr) => fr !== null).length - a.frets.filter((fr) => fr !== null).length,
    );
    chordList.appendChild(renderChordCard(params.pitchClasses, filtered, truncated && !isFiltered, params.tuning));
    chordSummary.textContent = `· ${filtered.length} fingering${filtered.length === 1 ? "" : "s"} for ${chordName(params.pitchClasses).primary}${params.stringsUsedMin > 2 || params.stringsUsedMax < 6 ? ` · ${params.stringsUsedMin}-${params.stringsUsedMax} strings` : ""}${extraLabel}`;
  }

  form.addEventListener("submit", (e) => {
    e.preventDefault();
    saveSpan(instrumentSelect.value);
    run();
  });

  // Live-update the chord list when "strings used" range changes.
  stringsUsedMinInput.addEventListener("input", () => run());
  stringsUsedMaxInput.addEventListener("input", () => run());
  rootBassInput.addEventListener("change", () => run());

  run();
});