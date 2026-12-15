import { useCallback } from 'react';
import type { DashboardRequest } from '@/backend/generated/DashboardRequest';
import type { Dim } from '@/backend/generated/Dim';
import type { DrillRequest } from '@/backend/generated/DrillRequest';
import type { StatementRow } from '@/backend/generated/StatementRow';
import type { Labels } from '@/features/consolidation/use-consolidation';
import { useCodeT } from '@/lib/i18n-helpers';

/** Value columns of the statement; `prior` and `landing` only when given. */
export type StatementColumn = 'reference' | 'compare' | 'variance' | 'variancePct' | 'prior' | 'landing';

/** Display label of a statement row (also used by the exports). */
export function statementRowLabel(row: StatementRow, tc: (key: string) => string, labels: Labels): string {
  switch (row.kind) {
    case 'FAMILY':
      return tc(`families.${row.code}`);
    case 'SUBTOTAL':
      return tc(`subtotals.${row.code}`);
    case 'SYSTEM':
      return labels.family(row.code);
    case 'ACCOUNT':
      return labels.account(row.code);
    case 'ENTITY':
      return labels.entity(row.code);
    case 'BU':
      return labels.bu(row.code);
  }
}

/** Display label of a statement row. */
export function useRowLabel(labels: Labels) {
  const { tc } = useCodeT();
  return useCallback((row: StatementRow) => statementRowLabel(row, tc, labels), [tc, labels]);
}

/**
 * Dimensions and key of a row in the engine, for its source lines
 * (EX-D10). A balance sums several families: it has no single key.
 */
export function drillKeyOf(row: StatementRow): { dims: Dim[]; key: string[] } | null {
  const account = row.account ?? (row.kind === 'SYSTEM' ? row.code : null);
  if (row.kind === 'SUBTOTAL') return null;
  if (row.kind === 'FAMILY' || (row.kind === 'SYSTEM' && !row.entity)) {
    return { dims: [{ kind: 'FAMILY' }], key: [row.family ?? row.code] };
  }
  if (!account) return null;
  if (row.bu) return { dims: [{ kind: 'ACCOUNT' }, { kind: 'BU' }], key: [account, row.bu] };
  if (row.entity) return { dims: [{ kind: 'ACCOUNT' }, { kind: 'ENTITY' }], key: [account, row.entity] };
  return { dims: [{ kind: 'ACCOUNT' }], key: [account] };
}

/** Drill request of a row for one column; null for a computed column. */
export function drillRequestOf(
  row: StatementRow,
  column: StatementColumn,
  request: DashboardRequest,
  prior: { version: string; from: string; to: string } | null,
): DrillRequest | null {
  const k = drillKeyOf(row);
  if (!k || column === 'landing') return null;
  const isPrior = column === 'prior';
  if (isPrior && !prior) return null;
  const version =
    isPrior && prior ? prior.version : column === 'reference' ? request.reference : request.compare;
  return {
    query: {
      perimeter: request.perimeter,
      from: isPrior && prior ? prior.from : request.from,
      to: isPrior && prior ? prior.to : request.to,
      versions: [version],
      mode: request.mode,
      allocation: request.allocation,
      dims: k.dims,
      // N-1 is read twelve months earlier, never aligned.
      alignTo: isPrior ? null : request.alignment === 'FISCAL_YEAR' ? request.compare : null,
    },
    version,
    key: k.key,
  };
}

/** Rows one level below: children, or the lines a balance sums. */
export function childrenOf(rows: StatementRow[], row: StatementRow): StatementRow[] {
  if (row.kind === 'SUBTOTAL') {
    const ids = new Set(row.members);
    return rows.filter((r) => ids.has(r.id));
  }
  return rows.filter((r) => r.parentId === row.id);
}
