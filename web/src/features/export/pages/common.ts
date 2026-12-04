import { bps, money, text, type XCell } from '../document';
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
