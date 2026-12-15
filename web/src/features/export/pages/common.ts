import { bps, money, text, type XCalc, type XCell } from '../document';
import type { Kit } from '../kit';

/** Figures compared on every page: reference, compare, variance. */
export interface Figures {
  reference: number;
  compare: number;
  variance: number;
  varianceBps: number | null;
}

/** Header of the four comparison columns. */
export function figuresHeader(kit: Kit, reference: string, compare: string): string[] {
  return [
    kit.labels.version(reference),
    kit.labels.version(compare),
    kit.tr('common.variance'),
    kit.tr('common.variancePct'),
  ];
}

export function figuresCells(f: Figures): XCell[] {
  return [money(f.reference), money(f.compare), money(f.variance), bps(f.varianceBps)];
}

/**
 * Formulas of the four comparison columns starting at column `at`:
 * variance = compare − reference, rate = variance / |reference|. `tone`
 * colours the variances by sign (favourable ≥ 0 in the core).
 */
export function figuresCalc(at: number, tone = true): XCalc[] {
  return [
    { op: 'diff', col: at + 2, a: at, b: at + 1, tone },
    { op: 'pct', col: at + 3, num: at + 2, den: at, tone },
  ];
}

/** A cascade ends on the start plus every step: END = Σ the rows above it. */
export function cascadeCalc(steps: { kind: string }[]): XCalc[] {
  const end = steps.findIndex((s) => s.kind === 'END');
  return end > 0 ? [{ op: 'sum', row: end, of: steps.slice(0, end).map((_, i) => i) }] : [];
}

/** Label of a cascade step (start, end, « others », family or entity). */
export function stepLabel(
  kit: Kit,
  code: string,
  by: 'line' | 'entity' | 'effect',
  start: string,
  end: string,
): string {
  if (code === 'REFERENCE') return start;
  if (code === 'COMPARE') return end;
  if (code === 'OTHERS') return kit.tr('steps.OTHERS');
  if (by === 'effect') return kit.tr(`bridge.effects.${code}`);
  return by === 'entity' ? kit.labels.entity(code) : kit.labels.family(code);
}

export const label = text;
