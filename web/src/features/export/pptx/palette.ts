/**
 * Colours of the exported slides (light theme of DESIGN §2, without `#`).
 * The holding colour replaces the accent; `DOWN` is used by cascades only,
 * so that the chart post-processing can find their decrease series.
 */
export const INK = '0B1220';
export const TEXT_2 = '475467';
export const TEXT_3 = '98A2B3';
export const BORDER = 'E4E7EC';
export const SURFACE_2 = 'F1F3F6';
export const GRAPHITE = '344054';
export const UP = '0E8A5F';
export const DOWN = 'C2362B';
export const DEFAULT_ACCENT = '1F4FD8';
/** Series colours after the accent (chart tokens 2 to 8). */
export const SERIES = ['19A7CE', '7A5AF8', 'E07A2F', '2BAE66', 'D6409F', '8A94A6', 'C9A227'];
export const FONT = 'Calibri';

/** `#1f4fd8` → `1F4FD8`; anything else falls back to the default accent. */
export function hex(color: string | null | undefined): string {
  const m = /^#?([0-9a-f]{6})$/i.exec(color ?? '');
  return m?.[1] ? m[1].toUpperCase() : DEFAULT_ACCENT;
}
