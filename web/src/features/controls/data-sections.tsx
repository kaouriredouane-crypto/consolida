import type { ReactNode } from 'react';
import type { ControlStatus } from '@/backend/generated/ControlStatus';
import type { DataControls } from '@/backend/generated/DataControls';
import { StatusChip, type Tone } from '@/components/ui/status-chip';
import type { Labels } from '@/features/consolidation/use-consolidation';
import { formatAmount, formatInteger, type Unit } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { statusTone } from './check-grid';

/** A titled block of the controls page, anchored for the summary cards. */
export function Section({
  code,
  status,
  children,
  action,
}: {
  code: string;
  status: ControlStatus;
  children: ReactNode;
  action?: ReactNode;
}) {
  const { tc } = useCodeT();
  return (
    <section
      id={`control-${code}`}
      className="scroll-mt-24 rounded-md border border-border bg-surface px-5 py-4 shadow-card sm:px-6"
      aria-labelledby={`control-${code}-title`}
      data-testid={`control-section-${code}`}
    >
      <header className="flex flex-wrap items-center justify-between gap-3">
        <h2 id={`control-${code}-title`} className="flex items-center gap-2 text-h3 font-semibold text-text">
          {tc(`controls.checks.${code}.title`)}
          <StatusChip tone={statusTone[status]}>{tc(`controls.status.${status}`)}</StatusChip>
        </h2>
        {action}
      </header>
      <p className="mt-1 text-small text-text-2">{tc(`controls.checks.${code}.help`)}</p>
      <div className="mt-3">{children}</div>
    </section>
  );
}

const reciprocityTone: Record<string, Tone> = {
  MATCHED: 'positive',
  WITHIN_THRESHOLD: 'warning',
  OVER_THRESHOLD: 'negative',
};

/** Reciprocity of the intragroup flows (EX-C11). */
export function ReciprocityBlock({ data, labels, unit }: { data: DataControls; labels: Labels; unit: Unit }) {
  const { t, tc } = useCodeT();
  if (data.reciprocity.length === 0)
    return <p className="text-small text-text-2">{t('controls.reciprocityNone')}</p>;
  const head = 'px-3 py-2 text-end caption-label text-text-3 whitespace-nowrap';
  const cell = 'px-3 py-2 text-end tabular whitespace-nowrap';
  return (
    <div tabIndex={0} className="scroll-region overflow-x-auto">
      <table className="w-full min-w-[620px] text-small" data-testid="control-reciprocity">
        <thead>
          <tr className="border-b border-border">
            <th scope="col" className="px-3 py-2 text-start caption-label text-text-3">
              {t('controls.flow')}
            </th>
            <th scope="col" className={head}>
              {t('consolidation.reciprocity.revenue')}
            </th>
            <th scope="col" className={head}>
              {t('consolidation.reciprocity.charge')}
            </th>
            <th scope="col" className={head}>
              {t('consolidation.reciprocity.gap')}
            </th>
            <th scope="col" className={head}>
              {t('consolidation.reciprocity.status')}
            </th>
          </tr>
        </thead>
        <tbody>
          {data.reciprocity.map((r) => (
            <tr key={`${r.seller}-${r.buyer}`} className="border-b border-border/60 last:border-0">
              <th scope="row" className="px-3 py-2 text-start font-medium text-text">
                {labels.entity(r.seller)} → {labels.entity(r.buyer)}
              </th>
              <td className={cell}>{formatAmount(r.revenue, unit)}</td>
              <td className={cell}>{formatAmount(r.charge, unit)}</td>
              <td className={`${cell} font-semibold`}>{formatAmount(r.gap, unit)}</td>
              <td className={cell}>
                <StatusChip tone={reciprocityTone[r.status] ?? 'neutral'}>
                  {tc(`consolidation.reciprocity.statuses.${r.status}`)}
                </StatusChip>
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

/** BUs with income or charges only: out of the margins (EX-C20). */
export function CoverageBlock({ data, labels, unit }: { data: DataControls; labels: Labels; unit: Unit }) {
  const { t } = useCodeT();
  const c = data.coverage;
  if (!c) return null;
  const list = (codes: string[]) => (codes.length ? codes.map(labels.bu).join(', ') : '—');
  return (
    <dl className="grid gap-3 text-small sm:grid-cols-3">
      <div>
        <dt className="caption-label text-text-3">{t('controls.complete')}</dt>
        <dd className="mt-1 text-text">{formatInteger(c.complete.length)}</dd>
      </div>
      <div>
        <dt className="caption-label text-text-3">
          {t('controls.chargesOnly', { value: formatAmount(Math.abs(c.unallocatedCosts), unit) })}
        </dt>
        <dd className="mt-1 text-text" data-testid="control-charges-only">
          {list(c.chargesOnly)}
        </dd>
      </div>
      <div>
        <dt className="caption-label text-text-3">
          {t('controls.revenueOnly', { value: formatAmount(c.unmatchedRevenue, unit) })}
        </dt>
        <dd className="mt-1 text-text">{list(c.revenueOnly)}</dd>
      </div>
    </dl>
  );
}
