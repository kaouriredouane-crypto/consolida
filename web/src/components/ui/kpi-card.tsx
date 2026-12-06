import { ArrowUpRight } from 'lucide-react';
import type { ReactNode } from 'react';
import { useTranslation } from 'react-i18next';
import { Sparkline } from '@/components/charts/sparkline';
import { cn } from '@/lib/cn';
import { VarianceChip } from './variance';

interface KpiCardProps {
  label: string;
  value: string;
  exact?: string | undefined;
  variance: string;
  variancePct?: string | undefined;
  favorable: boolean;
  up: boolean;
  budget: string;
  sparkActual: (number | null)[];
  sparkBudget: (number | null)[];
  /** Code of the reference version; « budget » when not given. */
  referenceLabel?: string | undefined;
  /** Extra lines under the variance (target, benchmark). */
  extra?: ReactNode;
  onDetails?: (() => void) | undefined;
  className?: string | undefined;
}

/**
 * KPI cell (DESIGN §5): one column of the indicator band, no box — the band
 * draws the rules. Uppercase caption, 32 px tabular value, variance in
 * colour, 12-month mini curve and a « Détail » link.
 */
export function KpiCard(props: KpiCardProps) {
  const { t } = useTranslation();
  const {
    label,
    value,
    exact,
    variance,
    variancePct,
    favorable,
    up,
    budget,
    sparkActual,
    sparkBudget,
    onDetails,
    className,
    referenceLabel,
    extra,
  } = props;
  return (
    <article
      className={cn('flex min-w-0 flex-col px-5 py-5', className)}
      aria-label={label}
      data-flight-scope
    >
      <h3 className="caption-label line-clamp-2 text-balance text-text-2" title={label}>
        {label}
      </h3>
      <p
        className="mt-3 text-kpi font-semibold tracking-[-0.03em] text-text tabular"
        title={exact}
        data-flight-origin="value"
      >
        {value}
      </p>
      <div className="mt-2 flex flex-wrap items-center gap-2">
        <VarianceChip favorable={favorable} up={up}>
          {variance}
          {variancePct ? <span className="font-medium opacity-80">· {variancePct}</span> : null}
        </VarianceChip>
        <span className="text-caption text-text-3 tabular">
          {referenceLabel
            ? t('kpis.vsReference', { version: referenceLabel, value: budget })
            : t('kpis.vsBudget', { value: budget })}
        </span>
      </div>
      {extra}
      <div className="mt-3 mb-1">
        <Sparkline
          actual={sparkActual}
          budget={sparkBudget}
          label={`${label} — ${t(referenceLabel ? 'kpis.trendVersions' : 'kpis.trend')}`}
        />
      </div>
      {onDetails ? (
        <button
          type="button"
          onClick={onDetails}
          data-testid="kpi-details"
          className="mt-auto inline-flex pt-2 items-center gap-1 self-start rounded-sm text-small font-medium text-accent hover:underline"
        >
          {t('common.details')}
          <ArrowUpRight className="size-3.5" aria-hidden="true" />
        </button>
      ) : null}
    </article>
  );
}
