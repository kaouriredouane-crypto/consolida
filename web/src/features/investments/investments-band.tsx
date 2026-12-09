import type { InvestmentsView } from '@/backend/generated/InvestmentsView';
import { money } from '@/features/assets/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { useFilters } from '@/stores/filters';

function Cell(props: { id: string; label: string; value: string; hint: string; alert?: boolean }) {
  return (
    <article
      className="flex min-w-0 flex-col border-t border-border px-4 py-4"
      aria-label={props.label}
      data-testid={`iv-kpi-${props.id}`}
    >
      <h4 className="caption-label line-clamp-2 text-balance text-text-2">{props.label}</h4>
      <p
        className={`mt-2 text-h2 font-semibold tracking-[-0.02em] tabular ${props.alert ? 'text-warning-text' : 'text-text'}`}
      >
        {props.value}
      </p>
      <p className="mt-2 text-caption text-text-3">{props.hint}</p>
    </article>
  );
}

/** Cost, VAT, payments of the year and depreciation added by the projects. */
export function InvestmentsBand({ view, year }: { view: InvestmentsView; year: number }) {
  const { t } = useCodeT();
  const unit = useFilters((s) => s.unit);
  const all = view.projects.flatMap((p) => p.payments);
  const cost = view.projects.reduce((s, p) => s + p.investment.cost, 0);
  const vat = all.reduce((s, c) => s + c.vat, 0);
  const inYear = all.filter((c) => view.months.includes(c.period)).reduce((s, c) => s + c.net + c.vat, 0);
  const total = (k: 'register' | 'projects') =>
    view.dotations.reduce((s, d) => s + d[k].reduce((a, b) => a + b, 0), 0);
  const published = view.dotations.reduce((s, d) => s + d.published.reduce((a, b) => a + b, 0), 0);
  return (
    <section aria-labelledby="iv-band-title" className="border-t border-rule-strong" data-testid="iv-band">
      <h3 id="iv-band-title" className="kicker pt-3">
        {t('investments.band', { version: view.version, entity: view.entity })}
      </h3>
      <div className="grid grid-cols-2 xl:grid-cols-6">
        <Cell
          id="cost"
          label={t('investments.kpis.cost')}
          value={money(cost, unit)}
          hint={t('investments.kpis.costHint', { count: view.projects.length })}
        />
        <Cell
          id="vat"
          label={t('investments.kpis.vat')}
          value={money(vat, unit)}
          hint={t('investments.kpis.vatHint')}
        />
        <Cell
          id="paid"
          label={t('investments.kpis.paid')}
          value={money(inYear, unit)}
          hint={t('investments.kpis.fiscalYear', { year })}
        />
        <Cell
          id="projects"
          label={t('investments.kpis.projects')}
          value={money(total('projects'), unit)}
          hint={t('investments.kpis.fiscalYear', { year })}
        />
        <Cell
          id="planned"
          label={t('investments.kpis.planned')}
          value={money(total('register') + total('projects'), unit)}
          hint={t('investments.kpis.plannedHint', { register: money(total('register'), unit) })}
        />
        <Cell
          id="published"
          label={t('investments.kpis.published')}
          value={money(published, unit)}
          hint={view.stale ? t('investments.kpis.stale') : t('investments.kpis.upToDate')}
          alert={view.stale}
        />
      </div>
    </section>
  );
}
