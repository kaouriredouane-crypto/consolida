import type { LandingMethod } from '@/backend/generated/LandingMethod';
import type { LandingReport } from '@/backend/generated/LandingReport';
import type { LandingRow } from '@/backend/generated/LandingRow';
import { VarianceChip } from '@/components/ui/variance';
import type { Labels } from '@/features/consolidation/use-consolidation';
import { cn } from '@/lib/cn';
import { formatAmount, formatBps, formatCents, type Unit } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';

export const METHODS: LandingMethod[] = ['BUDGET_REMAINING', 'TREND', 'MANUAL'];

interface Props {
  report: LandingReport;
  rows: LandingRow[];
  labels: Labels;
  unit: Unit;
  manualEnabled: boolean;
  onOverride: (account: string, method: LandingMethod) => void;
}

function Money({ cents, unit, strong }: { cents: number | null; unit: Unit; strong?: boolean }) {
  if (cents === null) return <span className="text-text-3">—</span>;
  return (
    <span
      title={formatCents(cents)}
      className={cn('tabular', cents < 0 && 'text-text-2', strong && 'font-semibold')}
    >
      {formatAmount(cents, unit)}
    </span>
  );
}

/** Landing per account: the three methods side by side, the chosen one highlighted. */
export function LandingTable({ report, rows, labels, unit, manualEnabled, onOverride }: Props) {
  const { t, tc } = useCodeT();
  const line = (r: LandingRow, kind: 'family' | 'account' | 'total') => {
    const strong = kind !== 'account';
    const name =
      kind === 'total'
        ? t('analysis.result')
        : kind === 'family'
          ? labels.family(r.family)
          : labels.account(r.account ?? '');
    const account = r.account;
    return (
      <tr
        key={`${r.family}-${account ?? kind}`}
        className={cn('border-b border-border', kind === 'total' && 'bg-surface-2')}
        data-testid={
          account ? `landing-row-${account}` : `landing-family-${kind === 'total' ? 'TOTAL' : r.family}`
        }
      >
        <th
          scope="row"
          className={cn(
            'sticky start-0 min-w-[11rem] px-4 py-2 text-start',
            kind === 'total' ? 'bg-surface-2' : 'bg-surface',
            strong ? 'font-semibold' : 'ps-8 font-normal',
          )}
        >
          {name}
        </th>
        <td className="px-3 py-2 text-end">
          <Money cents={r.actualToDate} unit={unit} strong={strong} />
        </td>
        <td className="px-3 py-2 text-end">
          <Money cents={r.budget} unit={unit} strong={strong} />
        </td>
        <td
          className={cn(
            'px-3 py-2 text-end',
            r.method === 'BUDGET_REMAINING' && account && 'bg-accent-soft/50',
          )}
        >
          <Money cents={r.budgetRemaining} unit={unit} strong={strong} />
        </td>
        <td className={cn('px-3 py-2 text-end', r.method === 'TREND' && account && 'bg-accent-soft/50')}>
          <Money cents={r.trend} unit={unit} strong={strong} />
        </td>
        <td className={cn('px-3 py-2 text-end', r.method === 'MANUAL' && account && 'bg-accent-soft/50')}>
          <Money cents={r.manual} unit={unit} strong={strong} />
        </td>
        <td className="px-3 py-2">
          {account ? (
            <select
              aria-label={t('analysis.landing.methodFor', { account: name })}
              value={r.method}
              onChange={(e) => onOverride(account, e.target.value as LandingMethod)}
              className="h-8 w-full min-w-[9rem] rounded-sm border border-border bg-surface px-2 text-small"
              data-testid={`landing-method-${account}`}
            >
              {METHODS.map((m) => (
                <option key={m} value={m} disabled={m === 'MANUAL' && !manualEnabled}>
                  {tc(`analysis.landing.methodsShort.${m}`)}
                </option>
              ))}
            </select>
          ) : null}
        </td>
        <td className="px-3 py-2 text-end">
          <Money cents={r.landing} unit={unit} strong />
        </td>
        <td className="px-3 py-2 text-end">
          {r.variance === 0 ? (
            <span className="text-caption text-text-3">—</span>
          ) : (
            <VarianceChip favorable={r.favorable} up={r.variance > 0}>
              {formatBps(r.varianceBps, { signed: true })}
            </VarianceChip>
          )}
        </td>
      </tr>
    );
  };

  return (
    <div className="relative overflow-x-auto rounded-md border border-border bg-surface shadow-card">
      <table className="w-full border-collapse text-body sm:min-w-[1040px]" data-testid="landing-table">
        <caption className="sr-only">{t('analysis.tabs.landing')}</caption>
        <thead>
          <tr className="border-b border-border text-small text-text-3">
            <th scope="col" className="sticky start-0 bg-surface px-4 py-3 text-start font-medium">
              {t('analysis.columns.account')}
            </th>
            {(['actual', 'budget', 'remaining', 'trend', 'manual'] as const).map((c) => (
              <th key={c} scope="col" className="px-3 py-3 text-end font-medium">
                {t(`analysis.landing.columns.${c}`)}
              </th>
            ))}
            <th scope="col" className="px-3 py-3 text-start font-medium">
              {t('analysis.landing.columns.method')}
            </th>
            <th scope="col" className="px-3 py-3 text-end font-medium text-text">
              {t('analysis.landing.columns.landing')}
            </th>
            <th scope="col" className="px-3 py-3 text-end font-medium">
              {t('analysis.landing.columns.variance')}
            </th>
          </tr>
        </thead>
        <tbody>
          {rows.map((r) => line(r, r.account === null ? 'family' : 'account'))}
          {line(report.total, 'total')}
        </tbody>
      </table>
    </div>
  );
}
