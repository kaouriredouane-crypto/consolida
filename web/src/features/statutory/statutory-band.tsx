import type { StatutoryView } from '@/backend/generated/StatutoryView';
import { money } from '@/features/assets/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { useFilters } from '@/stores/filters';
import { lineNet, linePrevious } from './format';

function Cell(props: { id: string; label: string; value: string; hint: string }) {
  return (
    <article
      className="flex min-w-0 flex-col border-t border-border px-4 py-4"
      aria-label={props.label}
      data-testid={`sc-kpi-${props.id}`}
    >
      <h4 className="caption-label line-clamp-2 text-balance text-text-2">{props.label}</h4>
      <p className="mt-2 text-h2 font-semibold tracking-[-0.02em] tabular text-text">{props.value}</p>
      <p className="mt-2 text-caption text-text-3">{props.hint}</p>
    </article>
  );
}

/** Total assets, group share of the result, minorities and goodwill, with N-1. */
export function StatutoryBand({ view }: { view: StatutoryView }) {
  const { t } = useCodeT();
  const unit = useFilters((s) => s.unit);
  const previous = (rows: StatutoryView['assets'], key: string) => {
    const p = linePrevious(rows, key);
    return p === null
      ? t('statements.status.noCompare')
      : t('statutory.band.previous', { value: money(p, unit) });
  };
  const consolidated = view.perimeter.filter((r) => r.method !== 'EXCLUDED').length;
  return (
    <section aria-labelledby="sc-band-title" className="border-t border-rule-strong" data-testid="sc-band">
      <h3 id="sc-band-title" className="kicker pt-3">
        {t('statutory.band.entities', { count: consolidated })}
      </h3>
      <div className="grid grid-cols-2 xl:grid-cols-4">
        <Cell
          id="assets"
          label={t('statutory.band.totalAssets')}
          value={money(lineNet(view.assets, 'totalAssets'), unit)}
          hint={previous(view.assets, 'totalAssets')}
        />
        <Cell
          id="group"
          label={t('statutory.band.groupResult')}
          value={money(lineNet(view.income, 'groupResult'), unit)}
          hint={previous(view.income, 'groupResult')}
        />
        <Cell
          id="minorities"
          label={t('statutory.band.minorities')}
          value={money(lineNet(view.liabilities, 'minorityInterests'), unit)}
          hint={previous(view.liabilities, 'minorityInterests')}
        />
        <Cell
          id="goodwill"
          label={t('statutory.band.goodwill')}
          value={money(lineNet(view.assets, 'goodwill'), unit)}
          hint={previous(view.assets, 'goodwill')}
        />
      </div>
    </section>
  );
}
