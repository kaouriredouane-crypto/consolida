import type { TrendSeries } from '@/backend/generated/TrendSeries';
import { formatAmount, type Unit } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';

/** Full-year landing of the indicator: methods and band (EX-V04). */
export function LandingPanel({
  series,
  reference,
  unit,
}: {
  series: TrendSeries;
  reference: string;
  unit: Unit;
}) {
  const { t, tc } = useCodeT();
  const l = series.landing;
  const figure = (label: string, value: string, testId: string, strong = false) => (
    <div className="rounded-md border border-border bg-surface px-4 py-3 shadow-card">
      <dt className="caption-label text-text-3">{label}</dt>
      <dd
        className={`mt-1 tabular ${strong ? 'text-h2 font-semibold text-text' : 'text-h3 font-semibold text-text'}`}
        data-testid={testId}
      >
        {value}
      </dd>
    </div>
  );
  return (
    <section aria-labelledby="landing-title" className="flex flex-col gap-3">
      <h2 id="landing-title" className="text-h3 font-semibold text-text">
        {t('trends.landingTitle')}
      </h2>
      <dl className="grid gap-3 sm:grid-cols-2 lg:grid-cols-4">
        {figure(t('trends.actualToDate'), formatAmount(l.actualToDate, unit), 'trend-actual')}
        {figure(
          t('trends.referenceYear', { version: reference }),
          formatAmount(l.reference, unit),
          'trend-reference',
        )}
        {figure(t('trends.central'), formatAmount(l.central, unit), 'trend-central', true)}
        {figure(
          t('trends.band'),
          t('trends.bandValue', { low: formatAmount(l.low, unit), high: formatAmount(l.high, unit) }),
          'trend-band',
        )}
      </dl>
      <ul className="flex flex-wrap gap-x-6 gap-y-1 text-small text-text-2" data-testid="trend-methods">
        {l.methods.map((m) => (
          <li key={m.method}>
            {tc(`analysis.landing.methods.${m.method}`)} :{' '}
            <span className="font-medium text-text tabular">{formatAmount(m.amount, unit)}</span>
          </li>
        ))}
        {l.priorMethod !== null ? (
          <li>
            {t('trends.priorMethod')} :{' '}
            <span className="font-medium text-text tabular">{formatAmount(l.priorMethod, unit)}</span>
          </li>
        ) : null}
      </ul>
    </section>
  );
}
