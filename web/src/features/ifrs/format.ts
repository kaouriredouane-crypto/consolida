import type { IfrsStatus } from '@/backend/generated/IfrsStatus';
import type { Standard } from '@/backend/generated/Standard';
import type { Tone } from '@/components/ui/status-chip';

type Exists = (key: string) => boolean;
type Tr = (key: string, params?: Record<string, string>) => string;

/** `IFRS 16`, `IAS 19`… */
export const standardName = (s: Standard) => s.replace(/^(IFRS|IAS)/, '$1 ');

/** Citation of the paragraphs (`IFRS 16 §22`, … from the core): `IFRS 16 §22, §26`. */
export function citation(s: Standard, paragraphs: string[]): string {
  const prefix = `${standardName(s)} `;
  const marks = paragraphs.map((p) => (p.startsWith(prefix) ? p.slice(prefix.length) : p));
  return `${prefix}${marks.join(', ')}`;
}

export function statusTone(s: IfrsStatus): Tone {
  switch (s) {
    case 'VALIDATED':
      return 'positive';
    case 'REJECTED':
      return 'negative';
    default:
      return 'warning';
  }
}

/** Order of the standards on the page (the deferred tax last). */
export const STANDARDS: Standard[] = ['IFRS16', 'IAS19', 'IAS38', 'IAS36', 'IAS12'];

/** Label of an account of a restatement: dedicated, CGNC, or its code alone. */
export function accountLabel(code: string, tr: Tr, exists: Exists): string {
  for (const key of [`ifrs.accounts.${code}`, `accounts.${code}`, `ifrs.accounts.${code.slice(0, 3)}`]) {
    if (exists(key)) return tr(key);
  }
  return tr('ifrs.lines.account', { code });
}

/** Unique key of a register row. */
export const rowKey = (r: { entity: string; code: string }) => `${r.entity}|${r.code}`;
