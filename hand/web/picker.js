// Pure picker state logic for the chord catalog (no DOM / WebGL).
// Root and Quality buttons are enabled when ANY fingering exists for that
// combination; selecting one then resolves to an available variant rather than
// disabling the button because the previously selected variant lacks it.

export function chordFor(chords, pick) {
  return chords.find((c) =>
    c.root === pick.root && c.quality === pick.quality && c.variant === pick.variant) || null;
}

export function isAvailable(chords, pick, key, value) {
  const candidate = { ...pick, [key]: value };
  if (key === 'root') return chords.some((c) => c.root === value);
  if (key === 'quality') {
    return chords.some((c) => c.root === candidate.root && c.quality === value);
  }
  return chordFor(chords, candidate) !== null;
}

/** Resolve a pick to a real chord, falling back to another variant if needed. */
export function resolvePick(chords, pick) {
  const exact = chordFor(chords, pick);
  if (exact) return { pick, chord: exact };
  const sameRootQuality = chords.find((c) =>
    c.root === pick.root && c.quality === pick.quality);
  if (sameRootQuality) {
    const next = { ...pick, variant: sameRootQuality.variant };
    return { pick: next, chord: sameRootQuality };
  }
  const first = chords.find((c) => c.root === pick.root) || chords[0] || null;
  return {
    pick: first ? { root: first.root, quality: first.quality, variant: first.variant } : pick,
    chord: first,
  };
}
