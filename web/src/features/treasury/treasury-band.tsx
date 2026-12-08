import type { TreasuryIndicator } from '@/backend/generated/TreasuryIndicator';
import { VarianceChip } from '@/components/ui/variance';
import { useCodeT } from '@/lib/i18n-helpers';
import { useFilters } from '@/stores/filters';
import { treasuryDelta, treasuryValue } from './format';

const ORDER = ['dso', 'dpo', 'dio', 'cycle', 'wcrDays', 'netCash'];

function Cell({ indicator }: { indicator: TreasuryIndicator }) {
  const { tc } = useCodeT();
  const unit = useFilters((s) => s.unit);
  const label = tc(`treasury.indicators.${indicator.key}`);
  const { delta, favorable } = indicator;
  const previous = treasuryValue(tc, indicator.unit, indicator.previous, unit);
  return (
    <article
      className="flex min-w-0 flex-col border-t border-border px-4 py-4"
      aria-label={label}
      data-testid={`tr-kpi-${indicator.key}`}
    >
      <h4 className="caption-label line-clamp-2 text-balance text-text-2" title={label}>
        {label}
      </h4>
      <p className="mt-2 text-h2 font-semibold tracking-[-0.02em] text-text tabular">
        {treasuryValue(tc, indicator.unit, indicator.value, unit)}
      </p>
      <div className="mt-1 flex flex-wrap items-center gap-x-2 gap-y-1">
        {delta !== null && delta !== 0 && favorable !== null ? (
          <VarianceChip favorable={favorable} up={delta > 0}>
            {treasuryDelta(tc, indicator.unit, delta, unit)}
          </VarianceChip>
        ) : null}
        {indicator.previous !== null ? (
          <span className="text-caption text-text-3 tabular">
            {tc('treasury.previous', { value: previous })}
          </span>
        ) : null}
      </div>
      <p className="mt-2 text-caption text-text-3">{tc(`treasury.hints.${indicator.key}`)}</p>
    </article>
  );
}

/** Delays in days and net cash, with their change on the previous month. */
export function TreasuryBand({ indicators }: { indicators: TreasuryIndicator[] }) {
  const { t } = useCodeT();
  const items = ORDER.map((k) => indicators.find((i) => i.key === k)).filter(
    (i): i is TreasuryIndicator => i !== undefined,
  );
  return (
    <section
      aria-labelledby="tr-band-title"
      className="border-t border-rule-strong"
      data-testid="tr-indicators"
    >
      <h3 id="tr-band-title" className="kicker pt-3">
        {t('treasury.band')}
      </h3>
      <div className="grid grid-cols-2 md:grid-cols-3 xl:grid-cols-6">
        {items.map((i) => (
          <Cell key={i.key} indicator={i} />
        ))}
      </div>
    </section>
  );
}
