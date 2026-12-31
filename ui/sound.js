// Evens out what the voices make: some are barely heard.

/** How many times louder a quiet recording has to be played. Loud ones stay as they are, and nothing is distorted. */
export function boost(wave) {
  let sum = 0, peak = 0;
  for (const sample of wave) {
    sum += sample * sample;
    peak = Math.max(peak, Math.abs(sample));
  }
  return Math.max(1, Math.min(8, 0.1 / Math.sqrt(sum / wave.length), 0.95 / peak));
}
