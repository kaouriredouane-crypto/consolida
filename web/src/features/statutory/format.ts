import type { Link } from '@/backend/generated/Link';
import type { Method } from '@/backend/generated/Method';

/** `HO → UB`. */
export const linkLabel = (l: Pick<Link, 'holder' | 'subsidiary'>) => `${l.holder} → ${l.subsidiary}`;

/** Chip tone of a consolidation method. */
export function methodTone(m: Method): 'accent' | 'positive' | 'warning' | 'neutral' {
  switch (m) {
    case 'PARENT':
      return 'accent';
    case 'FULL':
      return 'positive';
    case 'PROPORTIONAL':
    case 'EQUITY':
      return 'warning';
    default:
      return 'neutral';
  }
}

/** Net amount of a statement line, 0 when absent. */
export const lineNet = (rows: { key: string; net: number }[], key: string) =>
  rows.find((r) => r.key === key)?.net ?? 0;

/** N-1 amount of a statement line, `null` without a comparative. */
export const linePrevious = (rows: { key: string; previous: number | null }[], key: string) =>
  rows.find((r) => r.key === key)?.previous ?? null;
