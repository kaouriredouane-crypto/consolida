import { AlertTriangle, Info } from 'lucide-react';
import type { EngineWarning } from '@/backend/generated/EngineWarning';
import type { ResultCube } from '@/backend/generated/ResultCube';
import { formatAmount, formatPeriod, type Unit } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import type { Labels } from './use-consolidation';

export function useWarningText() {
  const { t, locale } = useCodeT();
  return (w: EngineWarning): string => {
    switch (w.kind) {
      case 'RATE_FALLBACK':
        return t('consolidation.warnings.rateFallback', {
          pair: `${w.from}/${w.to}`,
          type: w.rate_type,
          period: formatPeriod(w.period, locale, 'short'),
          used: formatPeriod(w.used_period, locale, 'short'),
        });
      case 'RATE_MISSING':
        return t('consolidation.warnings.rateMissing', {
          pair: `${w.from}/${w.to}`,
          type: w.rate_type,
          period: formatPeriod(w.period, locale, 'short'),
        });
      case 'EMPTY_KEY':
        return t('consolidation.warnings.emptyKeyOf', { key: w.key, version: w.version });
    }
  };
}

/** Margin coverage (EX-C20, EX-C21), engine warnings and lines to classify. */
export function CoveragePanel({ cube, labels, unit }: { cube: ResultCube; labels: Labels; unit: Unit }) {
  const { t } = useCodeT();
  const warningText = useWarningText();
  const names = (codes: string[]) => codes.map(labels.bu).join(', ');
  return (
    <div className="flex flex-col gap-3">
      <section
        aria-label={t('consolidation.coverage.title')}
        className="rounded-md border border-border bg-surface px-5 py-4 shadow-card"
        data-testid="conso-coverage"
      >
        <h2 className="flex items-center gap-2 text-h3 font-semibold">
          <Info aria-hidden="true" className="size-4 text-accent" />
          {t('consolidation.coverage.title')}
        </h2>
        <ul className="mt-3 grid gap-3 md:grid-cols-2 xl:grid-cols-3">
          {cube.coverage.map((c) => (
            <li
              key={c.version}
              className="rounded-sm bg-surface-2 px-4 py-3 text-small text-text-2"
              data-testid={`coverage-${c.version}`}
            >
              <p className="font-semibold text-text">
                {c.version} ·{' '}
                {t('consolidation.coverage.margin', {
                  value: formatAmount(c.marginCompleteScope, unit),
                  count: String(c.complete.length),
                })}
              </p>
              {c.marginAfterAllocation !== null ? (
                <p className="mt-1">
                  {t('consolidation.coverage.afterAllocation', {
                    value: formatAmount(c.marginAfterAllocation, unit),
                  })}
                </p>
              ) : null}
              {c.chargesOnly.length > 0 ? (
                <p className="mt-1" data-testid="coverage-charges-only">
                  {t('consolidation.coverage.chargesOnly', {
                    value: formatAmount(c.unallocatedCosts, unit),
                    bus: names(c.chargesOnly),
                  })}
                </p>
              ) : null}
              {c.revenueOnly.length > 0 ? (
                <p className="mt-1">
                  {t('consolidation.coverage.revenueOnly', {
                    value: formatAmount(c.unmatchedRevenue, unit),
                    bus: names(c.revenueOnly),
                  })}
                </p>
              ) : null}
              {c.empty.length > 0 ? (
                <p className="mt-1 text-text-3">
                  {t('consolidation.coverage.empty', { bus: names(c.empty) })}
                </p>
              ) : null}
            </li>
          ))}
        </ul>
      </section>
      {cube.warnings.length > 0 || cube.toClassify.lines > 0 ? (
        <section
          aria-label={t('consolidation.warnings.title')}
          className="rounded-md border border-warning/40 bg-warning/8 px-5 py-4 text-small text-warning-text"
          data-testid="conso-warnings"
        >
          <h2 className="flex items-center gap-2 font-semibold">
            <AlertTriangle aria-hidden="true" className="size-4" />
            {t('consolidation.warnings.title')}
          </h2>
          <ul className="mt-2 list-disc ps-5">
            {cube.warnings.map((w, i) => (
              <li key={i}>{warningText(w)}</li>
            ))}
            {cube.toClassify.lines > 0 ? (
              <li data-testid="conso-to-classify">
                {t('consolidation.warnings.toClassify', {
                  count: String(cube.toClassify.lines),
                  value: formatAmount(cube.toClassify.cents, unit),
                })}
              </li>
            ) : null}
          </ul>
        </section>
      ) : null}
    </div>
  );
}
