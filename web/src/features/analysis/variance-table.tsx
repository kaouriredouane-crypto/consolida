import { AlertTriangle, ChevronRight, MessageSquare, MessageSquarePlus } from 'lucide-react';
import { Fragment, useMemo, useState } from 'react';
import type { Comment } from '@/backend/generated/Comment';
import type { SettingsView } from '@/backend/generated/SettingsView';
import type { VarianceReport } from '@/backend/generated/VarianceReport';
import type { VarianceRow } from '@/backend/generated/VarianceRow';
import { VarianceChip } from '@/components/ui/variance';
import type { Labels } from '@/features/consolidation/use-consolidation';
import { cn } from '@/lib/cn';
import { formatAmount, formatBps, formatCents, type Unit } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { chartOrder } from './use-analysis';
import { VpmDetail } from './vpm-detail';

interface Props {
  report: VarianceReport;
  view: SettingsView;
  labels: Labels;
  unit: Unit;
  /** Single entity of the perimeter: accounts can be commented. */
  entity: string | null;
  comments: Comment[];
  canComment: boolean;
  onComment: (account: string) => void;
}

function Money({ cents, unit, strong }: { cents: number; unit: Unit; strong?: boolean }) {
  return (
    <span
      title={formatCents(cents)}
      className={cn('tabular', cents < 0 && 'text-text-2', strong && 'font-semibold')}
    >
      {formatAmount(cents, unit)}
    </span>
  );
}

/** Variances by family and account, with direction, threshold and effects. */
export function VarianceTable({
  report,
  view,
  labels,
  unit,
  entity,
  comments,
  canComment,
  onComment,
}: Props) {
  const { t } = useCodeT();
  const [effects, setEffects] = useState<string | null>(null);
  const rows = useMemo(
    () => chartOrder(report.rows, new Map(view.settings.accounts.map((a) => [a.code, a.sort]))),
    [report, view],
  );
  const countOf = (account: string) =>
    entity
      ? comments.filter((c) => c.entity === entity && c.account === account && c.version === report.compare)
          .length
      : 0;

  const line = (r: VarianceRow, kind: 'family' | 'account' | 'total') => {
    const name =
      kind === 'total'
        ? t('analysis.result')
        : kind === 'family'
          ? labels.family(r.family)
          : labels.account(r.account ?? '');
    const strong = kind !== 'account';
    const account = r.account;
    const open = account !== null && effects === account;
    const count = account ? countOf(account) : 0;
    return (
      <Fragment key={`${r.family}-${account ?? kind}`}>
        <tr
          className={cn('border-b border-border', kind === 'total' && 'bg-surface-2')}
          data-testid={
            account ? `variance-row-${account}` : `variance-family-${kind === 'total' ? 'TOTAL' : r.family}`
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
            {r.vpm ? (
              <button
                type="button"
                aria-expanded={open}
                aria-label={t('analysis.effects.show', { account: name })}
                onClick={() => setEffects(open ? null : account)}
                className="inline-flex items-center gap-1.5 rounded-xs text-start hover:text-accent focus-visible:outline-2 focus-visible:outline-accent"
                data-testid={`vpm-toggle-${account ?? ''}`}
              >
                <ChevronRight
                  aria-hidden="true"
                  className={cn(
                    'size-4 shrink-0 transition-transform duration-150 rtl:-scale-x-100',
                    open && 'rotate-90 rtl:-rotate-90',
                  )}
                />
                {name}
              </button>
            ) : (
              name
            )}
          </th>
          <td className="px-3 py-2 text-end">
            <Money cents={r.reference} unit={unit} strong={strong} />
          </td>
          <td className="px-3 py-2 text-end">
            <Money cents={r.compare} unit={unit} strong={strong} />
          </td>
          <td className="px-3 py-2 text-end">
            <span
              title={formatCents(r.variance)}
              className={cn(
                'tabular',
                strong && 'font-semibold',
                r.favorable ? 'text-positive-text' : 'text-negative',
              )}
            >
              {formatAmount(r.variance, unit)}
            </span>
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
          <td className="px-3 py-2 text-center">
            {r.overThreshold && account ? (
              <span
                className="inline-flex text-warning-text"
                title={t('analysis.over')}
                data-testid={`over-threshold-${account}`}
              >
                <AlertTriangle className="size-4" aria-hidden="true" />
                <span className="sr-only">{t('analysis.over')}</span>
              </span>
            ) : null}
          </td>
          <td className="px-3 py-2 text-end">
            {account && entity && (canComment || count > 0) ? (
              <button
                type="button"
                onClick={() => onComment(account)}
                aria-label={t('analysis.comment', { account: name })}
                title={
                  count > 0 ? t('analysis.commentCount', { count }) : t('analysis.comment', { account: name })
                }
                className={cn(
                  'inline-flex h-7 items-center gap-1 rounded-sm px-1.5 text-caption font-medium focus-visible:outline-2 focus-visible:outline-accent',
                  count > 0 ? 'bg-accent-soft text-accent' : 'text-text-3 hover:bg-surface-2 hover:text-text',
                )}
                data-testid={`comment-open-${account}`}
              >
                {count > 0 ? (
                  <MessageSquare className="size-4" aria-hidden="true" />
                ) : (
                  <MessageSquarePlus className="size-4" aria-hidden="true" />
                )}
                {count > 0 ? count : null}
              </button>
            ) : null}
          </td>
        </tr>
        {open && r.vpm ? (
          <tr className="border-b border-border bg-surface-2/60">
            <td colSpan={7} className="px-4 py-3">
              <VpmDetail vpm={r.vpm} variance={r.variance} unit={unit} />
            </td>
          </tr>
        ) : null}
      </Fragment>
    );
  };

  return (
    <div className="relative overflow-x-auto rounded-md border border-border bg-surface shadow-card">
      <table className="w-full border-collapse text-body sm:min-w-[760px]" data-testid="variance-table">
        <caption className="sr-only">{t('analysis.tabs.variances')}</caption>
        <thead>
          <tr className="border-b border-border text-small text-text-3">
            <th scope="col" className="sticky start-0 bg-surface px-4 py-3 text-start font-medium">
              {t('analysis.columns.account')}
            </th>
            <th scope="col" className="px-3 py-3 text-end font-medium">
              <span className="block text-text">{report.reference}</span>
              <span className="block text-caption font-normal">{labels.version(report.reference)}</span>
            </th>
            <th scope="col" className="px-3 py-3 text-end font-medium">
              <span className="block text-text">{report.compare}</span>
              <span className="block text-caption font-normal">{labels.version(report.compare)}</span>
            </th>
            <th scope="col" className="px-3 py-3 text-end font-medium">
              {t('analysis.columns.variance')}
            </th>
            <th scope="col" className="px-3 py-3 text-end font-medium">
              {t('analysis.columns.pct')}
            </th>
            <th scope="col" className="px-3 py-3 text-center font-medium">
              {t('analysis.columns.threshold')}
            </th>
            <th scope="col" className="px-3 py-3">
              <span className="sr-only">{t('comments.title')}</span>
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
