import type { TreasuryPlanView } from '@/backend/generated/TreasuryPlanView';
import { formatAmount } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { useFilters } from '@/stores/filters';
import { columnLabel } from './format';

function Cell(props: { id: string; label: string; value: string; hint: string; alert?: boolean }) {
  return (
    <article
      className="flex min-w-0 flex-col border-t border-border px-4 py-4"
      aria-label={props.label}
      data-testid={`tp-kpi-${props.id}`}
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

/** Opening, lowest and closing cash, and the columns below zero. */
export function PlanBand({ view }: { view: TreasuryPlanView }) {
  const { t } = useCodeT();
  const unit = useFilters((s) => s.unit);
  const closing = view.lines.find((l) => l.key === 'closingCash');
  const last = closing?.values[closing.values.length - 1] ?? view.openingCash;
  const lowestColumn = view.columns.find((c) => c.key === view.lowestColumn);
  return (
    <section aria-labelledby="tp-band-title" className="border-t border-rule-strong" data-testid="tp-band">
      <h3 id="tp-band-title" className="kicker pt-3">
        {t('treasuryPlan.band')}
      </h3>
      <div className="grid grid-cols-2 xl:grid-cols-4">
        <Cell
          id="opening"
          label={t('treasuryPlan.kpis.opening')}
          value={formatAmount(view.openingCash, unit)}
          hint={t('treasuryPlan.kpis.openingHint', { period: view.period ?? '—' })}
        />
        <Cell
          id="lowest"
          label={t('treasuryPlan.kpis.lowest')}
          value={view.lowestCash === null ? 'n.d.' : formatAmount(view.lowestCash, unit)}
          hint={lowestColumn ? t('treasuryPlan.kpis.lowestHint', { column: columnLabel(lowestColumn) }) : '—'}
          alert={(view.lowestCash ?? 0) < 0}
        />
        <Cell
          id="closing"
          label={t('treasuryPlan.kpis.closing')}
          value={formatAmount(last, unit)}
          hint={t('treasuryPlan.kpis.closingHint', {
            column: columnLabel(view.columns[view.columns.length - 1]),
          })}
          alert={last < 0}
        />
        <Cell
          id="negative"
          label={t('treasuryPlan.kpis.negative')}
          value={String(view.negativeColumns)}
          hint={t('treasuryPlan.kpis.negativeHint', { count: String(view.columns.length) })}
          alert={view.negativeColumns > 0}
        />
      </div>
    </section>
  );
}
