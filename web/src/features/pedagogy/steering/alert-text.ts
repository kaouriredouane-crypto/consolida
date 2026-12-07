import type { AlertCode } from '@/backend/generated/AlertCode';
import type { PedAlert } from '@/backend/generated/PedAlert';
import { formatInteger, formatMoney } from '@/lib/format';
import { ppm } from '../format';

/** Views of the pedagogy screen an alert can lead to. */
export type SteeringTarget = 'report' | 'edit' | 'bridge' | null;

/** Where the user fixes or reads the cause of an alert. */
export function alertTarget(code: AlertCode, canEdit: boolean): SteeringTarget {
  switch (code) {
    case 'MISSING_TUITION':
      return canEdit ? 'bridge' : null;
    case 'VAC_SHARE_ABOVE_CAP':
    case 'NO_RATE':
    case 'UNKNOWN_PROGRAM':
    case 'EMPTY_COHORT':
      return canEdit ? 'edit' : 'report';
    case 'NEGATIVE_MARGIN':
    case 'NEGATIVE_COHORT_MARGIN':
      return null;
    default:
      return 'report';
  }
}

type Translate = (key: string, values?: Record<string, string>) => string;

/** One-line detail of an alert: measured value against its threshold. */
export function alertDetail(a: PedAlert, tc: Translate): string {
  const value = a.value ?? 0;
  const threshold = a.threshold ?? 0;
  const k = 'pedagogy.steering.alerts.detail';
  switch (a.code) {
    case 'VAC_SHARE_ABOVE_CAP':
      return tc(`${k}.vacShare`, { value: ppm(value), threshold: ppm(threshold) });
    case 'PERM_SHARE_BELOW_TARGET':
      return tc(`${k}.permShare`, { value: ppm(value), threshold: ppm(threshold) });
    case 'UNDER_SERVICE':
    case 'OVERTIME':
      if (!a.subject) return tc(`${k}.teachers`, { count: formatInteger(a.count) });
      return a.amount !== null
        ? tc(`${k}.overtime`, { value: ppm(value), amount: formatMoney(a.amount) })
        : tc(`${k}.service`, { value: ppm(value), threshold: ppm(threshold) });
    case 'NEGATIVE_MARGIN':
    case 'NEGATIVE_COHORT_MARGIN':
      return a.threshold !== null
        ? tc(`${k}.margin`, {
            amount: formatMoney(a.amount ?? 0),
            headcount: formatInteger(value),
            breakEven: formatInteger(threshold),
          })
        : tc(`${k}.marginOnly`, { amount: formatMoney(a.amount ?? 0) });
    case 'MISSING_TUITION':
      return tc(`${k}.tuition`);
    default:
      return a.line ? tc('pedagogy.warnings.line', { line: a.line }) : '';
  }
}

/** Alerts of the same code, kept in the order of the core (critical first). */
export function groupByCode(alerts: PedAlert[]): [AlertCode, PedAlert[]][] {
  const groups = new Map<AlertCode, PedAlert[]>();
  for (const a of alerts) groups.set(a.code, [...(groups.get(a.code) ?? []), a]);
  return [...groups.entries()];
}
