// Evens out what the voices make: some are barely heard, and ZONOS cannot speak slowly.

/** How many times louder a quiet recording has to be played. Loud ones stay as they are, and nothing is distorted. */
export function boost(wave) {
  let sum = 0, peak = 0;
  for (const sample of wave) {
    sum += sample * sample;
    peak = Math.max(peak, Math.abs(sample));
  }
  return Math.max(1, Math.min(8, 0.1 / Math.sqrt(sum / wave.length), 0.95 / peak));
}

/**
 * Makes speech `times` longer without making the voice deeper. It lays short overlapping pieces further apart,
 * and takes each one from where it continues the piece before it best (known as WSOLA).
 */
export function stretch(wave, rate, times) {
  const hop = Math.round(rate * 0.015), reach = Math.round(rate * 0.01), step = Math.ceil(rate / 12000);
  const out = new Float32Array(Math.round(wave.length * times));
  const at = (i) => wave[i] ?? 0;
  let last = 0;
  for (let to = 0; to < out.length; to += hop) {
    const ideal = Math.round(to / times);
    let from = ideal, least = Infinity;
    for (let start = ideal - reach; to && start <= ideal + reach; start += step) {
      let apart = 0;
      for (let i = 0; i < hop && apart < least; i += step) apart += (at(start + i) - at(last + hop + i)) ** 2;
      if (apart < least) [least, from] = [apart, start];
    }
    // Fades out the piece before while this one fades in. The two always add up to one.
    for (let i = 0; i < hop && to + i < out.length; i++) {
      const fade = to ? 0.5 - 0.5 * Math.cos((Math.PI * i) / hop) : 1;
      out[to + i] = at(from + i) * fade + at(last + hop + i) * (1 - fade);
    }
    last = from;
  }
  return out;
}
