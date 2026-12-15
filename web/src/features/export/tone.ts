import type { XCell, XSheet } from './document';
import { GAIN, INK, LOSS } from './pptx/palette';

/**
 * Columns of variances that the application shows in green or red: those
 * computed as a difference or a rate with `tone` (favourable when ≥ 0, as
 * the core decides). The sign is read from the core's value, not computed.
 */
export function tonedColumns(sheet: XSheet): Set<number> {
  const cols = new Set<number>();
  for (const c of sheet.calc ?? [])
    if ((c.op === 'diff' || c.op === 'pct') && c.tone !== false) cols.add(c.col);
  return cols;
}

/** Text colour of a cell: green or red in a variance column, ink otherwise. */
export function toneColor(cell: XCell | undefined, toned: boolean): string {
  if (!toned || !cell || (cell.k !== 'money' && cell.k !== 'bps') || cell.v === 0) return INK;
  return cell.v > 0 ? GAIN : LOSS;
}
