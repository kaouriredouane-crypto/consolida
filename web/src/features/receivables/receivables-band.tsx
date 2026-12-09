import type { ReceivablesView } from '@/backend/generated/ReceivablesView';
import { shortDate, money } from '@/features/assets/format';
import { formatDays } from '@/features/treasury/format';
import { formatBps } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { useFilters } from '@/stores/filters';

function Cell(props: { id: string; label: string; value: string; hint: string; alert?: boolean }) {
  return (
    <article
      className="flex min-w-0 flex-col border-t border-border px-4 py-4"
      aria-label={props.label}
      data-testid={`rc-kpi-${props.id}`}
    >
      <h4 className="caption-label line-clamp-2 text-balance text-text-2">{props.label}</h4>
      <p
        className={`mt-2 text-h2 font-semibold tracking-[-0.02em] tabular ${props.alert ? 'text-negative-text' : 'text-text'}`}
      >
        {props.value}
      </p>
      <p className="mt-2 text-caption text-text-3">{props.hint}</p>
    </article>
  );
}

/** Outstanding, overdue, over 90 days, DSO, concentration and gap with the balance. */
export function ReceivablesBand({ view }: { view: ReceivablesView }) {
  const { t, tc } = useCodeT();
  const unit = useFilters((s) => s.unit);
  const total = view.total;
  const closing = shortDate(view.closing);
  const gaps = view.warnings.some((w) => w.key === 'receivableGaps');
  return (
    <section aria-labelledby="rc-band-title" className="border-t border-rule-strong" data-testid="rc-band">
      <h3 id="rc-band-title" className="kicker pt-3">
        {t('receivables.band', { closing })}
      </h3>
      <div className="grid grid-cols-2 xl:grid-cols-6">
        <Cell
          id="total"
          label={t('receivables.kpis.total')}
          value={money(total.total, unit)}
          hint={t('receivables.kpis.totalHint', { n: view.customerCount })}
        />
        <Cell
          id="overdue"
          label={t('receivables.kpis.overdue')}
          value={money(total.overdue, unit)}
          hint={t('receivables.kpis.overdueHint')}
        />
        <Cell
          id="over90"
          label={t('receivables.kpis.over90')}
          value={money(total.over90, unit)}
          hint={t('receivables.kpis.over90Hint')}
          alert={total.over90 > 0}
        />
        <Cell
          id="dso"
          label={t('receivables.kpis.dso')}
          value={formatDays(tc, total.dso)}
          hint={t(total.dso === null ? 'receivables.kpis.dsoNone' : 'receivables.kpis.dsoHint')}
        />
        <Cell
          id="top"
          label={t('receivables.kpis.top')}
          value={formatBps(view.topShareBps)}
          hint={t('receivables.kpis.topHint')}
        />
        <Cell
          id="gap"
          label={t('receivables.kpis.gap')}
          value={money(view.gap, unit)}
          hint={gaps ? t('receivables.kpis.gapHint') : t('receivables.kpis.noGap')}
          alert={gaps}
        />
      </div>
    </section>
  );
}
