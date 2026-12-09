import type { AssetsView } from '@/backend/generated/AssetsView';
import { useCodeT } from '@/lib/i18n-helpers';
import { useFilters } from '@/stores/filters';
import { money, shortDate } from './format';

function Cell(props: { id: string; label: string; value: string; hint: string; alert?: boolean }) {
  return (
    <article
      className="flex min-w-0 flex-col border-t border-border px-4 py-4"
      aria-label={props.label}
      data-testid={`as-kpi-${props.id}`}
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

/** Gross value, depreciation, net value, movements and gaps with the balance. */
export function AssetsBand({ view }: { view: AssetsView }) {
  const { t } = useCodeT();
  const unit = useFilters((s) => s.unit);
  const total = view.total;
  const closing = shortDate(view.closing);
  // The core flags any gap of gross value, depreciation or expense.
  const gaps = view.warnings.some((w) => w.key === 'assetGaps');
  return (
    <section aria-labelledby="as-band-title" className="border-t border-rule-strong" data-testid="as-band">
      <h3 id="as-band-title" className="kicker pt-3">
        {t('assets.band', { closing })}
      </h3>
      <div className="grid grid-cols-2 xl:grid-cols-6">
        <Cell
          id="gross"
          label={t('assets.kpis.gross')}
          value={money(total.grossClosing, unit)}
          hint={t('assets.kpis.grossHint', { closing })}
        />
        <Cell
          id="dep"
          label={t('assets.kpis.dep')}
          value={money(total.depClosing, unit)}
          hint={t('assets.kpis.depHint')}
        />
        <Cell
          id="net"
          label={t('assets.kpis.net')}
          value={money(total.net, unit)}
          hint={t('assets.kpis.netHint')}
        />
        <Cell
          id="acquisitions"
          label={t('assets.kpis.acquisitions')}
          value={money(total.acquisitions, unit)}
          hint={t('assets.kpis.fiscalYear', { year: String(view.fiscalYear) })}
        />
        <Cell
          id="dotations"
          label={t('assets.kpis.dotations')}
          value={money(total.dotations, unit)}
          hint={t('assets.kpis.fiscalYear', { year: String(view.fiscalYear) })}
        />
        <Cell
          id="gap"
          label={t('assets.kpis.gap')}
          value={money(total.depGap, unit)}
          hint={
            gaps ? t('assets.kpis.gapHint', { gross: money(total.grossGap, unit) }) : t('assets.kpis.noGap')
          }
          alert={gaps}
        />
      </div>
    </section>
  );
}
