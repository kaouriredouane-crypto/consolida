import type { BillingView } from '@/backend/generated/BillingView';
import { money } from '@/features/assets/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { useFilters } from '@/stores/filters';

function Cell(props: { id: string; label: string; value: string; hint: string; alert?: boolean }) {
  return (
    <article
      className="flex min-w-0 flex-col border-t border-border px-4 py-4"
      aria-label={props.label}
      data-testid={`bl-kpi-${props.id}`}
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

/** What is left to collect, how much is past due, advances and drafts waiting to be issued. */
export function BillingBand({ view }: { view: BillingView }) {
  const { t } = useCodeT();
  const unit = useFilters((s) => s.unit);
  const advances = view.customers.reduce((s, c) => s + c.advances, 0);
  const drafts = view.documents.filter((d) => d.document.status === 'DRAFT').length;
  const issued = view.documents.filter(
    (d) => d.document.status === 'ISSUED' && d.document.kind === 'INVOICE',
  ).length;
  return (
    <section aria-labelledby="bl-band-title" className="border-t border-rule-strong" data-testid="bl-band">
      <h3 id="bl-band-title" className="kicker pt-3">
        {t('billing.band', { entity: view.entity, date: view.today })}
      </h3>
      <div className="grid grid-cols-2 xl:grid-cols-4">
        <Cell
          id="open"
          label={t('billing.kpis.open')}
          value={money(view.totalOpen, unit)}
          hint={t('billing.kpis.openHint', { count: view.openItems.length })}
        />
        <Cell
          id="overdue"
          label={t('billing.kpis.overdue')}
          value={money(view.totalOverdue, unit)}
          hint={t('billing.kpis.overdueHint')}
          alert={view.totalOverdue > 0}
        />
        <Cell
          id="advances"
          label={t('billing.kpis.advances')}
          value={money(advances, unit)}
          hint={t('billing.kpis.advancesHint')}
        />
        <Cell
          id="documents"
          label={t('billing.kpis.issued')}
          value={String(issued)}
          hint={t('billing.kpis.draftsHint', { count: drafts })}
        />
      </div>
    </section>
  );
}
