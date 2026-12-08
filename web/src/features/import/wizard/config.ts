import type { ColumnSpec } from '@/backend/generated/ColumnSpec';
import type { ImportConfig } from '@/backend/generated/ImportConfig';
import type { ImportField } from '@/backend/generated/ImportField';
import type { ImportTarget } from '@/backend/generated/ImportTarget';
import type { Orientation } from '@/backend/generated/Orientation';
import type { PeriodLabel } from '@/backend/generated/PeriodLabel';
import type { SheetAnalysis } from '@/backend/generated/SheetAnalysis';
import type { StructureView } from '@/backend/generated/StructureView';
import type { Version } from '@/backend/generated/Version';

export const FIELDS: readonly ImportField[] = [
  'ACCOUNT_CODE',
  'ACCOUNT_LABEL',
  'AMOUNT',
  'ACCOUNT_COLUMN',
  'DEBIT',
  'CREDIT',
  'PERIOD',
  'ENTITY',
  'BU',
  'PARTNER',
  'VERSION',
  'IGNORE',
];

/** Spreadsheet column name: 0 → A, 26 → AA. */
export function columnName(index: number): string {
  let n = index + 1;
  let out = '';
  while (n > 0) {
    const r = (n - 1) % 26;
    out = String.fromCharCode(65 + r) + out;
    n = Math.floor((n - 1) / 26);
  }
  return out;
}

/** Fields of a column of amounts of the row's account, with a period. */
const PERIOD_FIELDS: readonly ImportField[] = ['AMOUNT', 'DEBIT', 'CREDIT'];
export const hasPeriod = (field: ImportField) => PERIOD_FIELDS.includes(field);

export const hasField = (columns: ColumnSpec[], field: ImportField) => columns.some((c) => c.field === field);

/**
 * Layout implied by the chosen columns (step 3 shows it; the core reads
 * the columns themselves).
 */
export function orientationOf(columns: ColumnSpec[]): Orientation {
  if (hasField(columns, 'ACCOUNT_COLUMN')) return 'MONTHS_IN_ROWS';
  if (hasField(columns, 'PERIOD')) return 'PERIOD_COLUMN';
  return 'MONTHS_IN_COLUMNS';
}

/** Period label ↔ select value (`m:1`, `m:1:2027`, `q:2`, `h:1`, `y`). */
export function periodKey(p: PeriodLabel | null): string {
  if (!p) return '';
  switch (p.kind) {
    case 'month':
      return p.year === null ? `m:${p.month}` : `m:${p.month}:${p.year}`;
    case 'quarter':
      return `q:${p.n}`;
    case 'half':
      return `h:${p.n}`;
    default:
      return 'y';
  }
}

export function periodFromKey(key: string): PeriodLabel | null {
  const [kind, a, b] = key.split(':');
  const n = Number(a);
  if (kind === 'm' && n >= 1 && n <= 12) return { kind: 'month', month: n, year: b ? Number(b) : null };
  if (kind === 'q' && n >= 1 && n <= 4) return { kind: 'quarter', n };
  if (kind === 'h' && n >= 1 && n <= 2) return { kind: 'half', n };
  if (kind === 'y') return { kind: 'year' };
  return null;
}

/**
 * First month of the fiscal year named `year`: a year starting in January
 * is the calendar year; otherwise it ends in `year` (2027 = Sept. 2026 –
 * Aug. 2027). The user can change it in step 5.
 */
export function fiscalStart(year: number, startMonth: number): string {
  const m = Math.min(Math.max(startMonth, 1), 12);
  const y = m === 1 ? year : year - 1;
  return `${y}-${String(m).padStart(2, '0')}`;
}

/** BU value for figures without a BU: the « Non réparti » BU of the entity (core `UNALLOCATED`). */
export const UNALLOCATED = '*';

/** BU proposed: none for a trial balance (no analytical split yet), else the first active BU. */
function defaultBu(
  cols: SheetAnalysis['columns'],
  bus: { code: string; active: boolean }[],
  target: ImportTarget,
) {
  if (hasField(cols, 'BU')) return null;
  const balance = hasField(cols, 'DEBIT') || hasField(cols, 'CREDIT');
  if (target === 'AMOUNTS' && (balance || bus.every((b) => !b.active))) return UNALLOCATED;
  return bus.find((b) => b.active)?.code ?? null;
}

/** Configuration proposed after the analysis of a sheet. */
export function defaultConfig(
  analysis: SheetAnalysis,
  structure: StructureView,
  versions: Version[],
  target: ImportTarget = 'AMOUNTS',
): ImportConfig {
  const cols = analysis.columns;
  const entities = structure.entities.filter((n) => n.entity.active);
  const entity = hasField(cols, 'ENTITY') ? null : (entities[0]?.entity ?? null);
  const bus = entity ? (entities.find((n) => n.entity.code === entity.code)?.bus ?? []) : [];
  const openVersions = versions.filter((v) => !v.locked);
  const version = hasField(cols, 'VERSION') ? null : (openVersions[0] ?? null);
  const year = version?.fiscalYear ?? new Date().getFullYear();
  return {
    target,
    headerRow: analysis.headerRow,
    firstRow: analysis.firstRow,
    lastRow: analysis.lastRow,
    columns: cols,
    startPeriod: fiscalStart(year, entity?.fyStartMonth ?? 1),
    entity: entity?.code ?? null,
    bu: defaultBu(cols, bus, target),
    version: version?.code ?? null,
  };
}
