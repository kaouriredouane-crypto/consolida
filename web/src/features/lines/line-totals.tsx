import { Info } from 'lucide-react';
import type { LineReport } from '@/backend/generated/LineReport';
import { VarianceText } from '@/components/ui/variance';
import type { Labels } from '@/features/consolidation/use-consolidation';
import { formatAmount, formatBps, formatMoney, type Unit } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';

interface Props {
  report: LineReport;
  labels: Labels;
  unit: Unit;
  onOpen: () => void;
}

/** Totals of the line: compared version, reference, variance in amount and in %. */
export function LineTotals({ report, labels, unit, onOpen }: Props) {
  const { t } = useCodeT();
  const f = report.total;
  const tile = 'flex min-w-0 flex-col gap-1 rounded-md border border-border bg-surface p-4 shadow-card';
  return (
    <div className="flex flex-col gap-2">
      <div className="grid grid-cols-2 gap-3 md:grid-cols-4 md:gap-6" data-testid="lines-totals">
        <button
          type="button"
          className={`${tile} text-start hover:border-accent`}
          onClick={onOpen}
          data-testid="lines-total-compare"
        >
          <span className="caption-label truncate text-text-2">{labels.version(report.compare)}</span>
          <span className="text-h2 font-semibold tabular text-text" title={formatMoney(f.compare)}>
            {formatAmount(f.compare, unit)}
          </span>
        </button>
        <div className={tile}>
          <span className="caption-label truncate text-text-2">{labels.version(report.reference)}</span>
          <span className="text-h2 font-semibold tabular text-text-2" title={formatMoney(f.reference)}>
            {formatAmount(f.reference, unit)}
          </span>
        </div>
        <div className={tile}>
          <span className="caption-label truncate text-text-2">{t('common.variance')}</span>
          <span className="text-h2 font-semibold">
            <VarianceText
              favorable={f.favorable}
            >{`${f.variance > 0 ? '+' : ''}${formatAmount(f.variance, unit)}`}</VarianceText>
          </span>
        </div>
        <div className={tile}>
          <span className="caption-label truncate text-text-2">{t('common.variancePct')}</span>
          <span className="text-h2 font-semibold">
            <VarianceText favorable={f.favorable}>{formatBps(f.varianceBps, { signed: true })}</VarianceText>
          </span>
        </div>
      </div>
      {report.charge ? (
        <p className="flex items-center gap-1.5 text-caption text-text-3" data-testid="lines-charge">
          <Info className="size-3.5" aria-hidden="true" />
          {t('lines.charge')}
        </p>
      ) : null}
    </div>
  );
}
