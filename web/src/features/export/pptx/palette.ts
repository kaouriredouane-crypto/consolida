/**
 * Colours of the exported slides (light « Éditorial de cabinet » theme of DESIGN §2, without `#`).
 * The holding colour replaces the accent; `DOWN` is used by cascades only,
 * so that the chart post-processing can find their decrease series.
 */
export const INK = '18160F';
export const TEXT_2 = '48433A';
export const TEXT_3 = '6B6457';
export const BORDER = 'D9CFBD';
export const SURFACE_2 = 'ECE5D7';
export const UP = '2E6A3E';
export const DOWN = 'A8321D';
export const GRAPHITE = '18160F';
export const DEFAULT_ACCENT = '1F3A5C';
/** Series colours after the accent (chart tokens 2 to 8). */
export const SERIES = ['2F6F73', 'B07A1E', '7A2E1F', '6B7A2A', '6B3E66', '8A8172', 'C2A878'];
export const SURFACE = 'F4EFE6';
/** Paper of the pages (background token) and the editorial marks (kickers). */
export const PAPER = 'F4EFE5';
export const KICKER = '7A2E1F';
/** Variances in text: positive and negative tokens, AA on paper. */
export const GAIN = '2A6139';
export const LOSS = 'A8321D';
/** Body font of the slides and serif of the titles, installed with every Office. */
export const FONT = 'Arial';
export const TITLE_FONT = 'Georgia';

/** `#1f3a5c` → `1F3A5C`; anything else falls back to the default accent. */
export function hex(color: string | null | undefined): string {
  const m = /^#?([0-9a-f]{6})$/i.exec(color ?? '');
  return m?.[1] ? m[1].toUpperCase() : DEFAULT_ACCENT;
}
