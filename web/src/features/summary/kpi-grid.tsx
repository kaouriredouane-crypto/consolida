import type { KpiCard as Kpi } from '@/backend/generated/KpiCard';
import type { ProjectSettings } from '@/backend/generated/ProjectSettings';
import { KpiCard } from '@/components/ui/kpi-card';
import type { Labels } from '@/features/consolidation/use-consolidation';
import { formatBps, formatCents, formatCompact, formatMoney, formatPoints } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';

export function formatKpiValue(kpi: Kpi, value: number | null): string {
  if (value === null) return '—';
  switch (kpi.unit) {
    case 'PERCENT':
      return formatBps(value);
    case 'MONEY_PER_UNIT':
      return formatMoney(value);
    default:
      return formatCompact(value);
  }
}

export function formatKpiVariance(kpi: Kpi): string {
  if (kpi.variance === null) return '—';
  if (kpi.unit === 'PERCENT') return formatPoints(kpi.variance);
  const sign = kpi.variance > 0 ? '+' : kpi.variance < 0 ? '−' : '';
  const abs = Math.abs(kpi.variance);
  return `${sign}${kpi.unit === 'MONEY_PER_UNIT' ? formatMoney(abs) : formatCompact(abs)}`;
}

interface Props {
  kpis: Kpi[];
  reference: string;
  labels: Labels;
  settings: ProjectSettings;
  onDetails: (kpi: Kpi) => void;
  mobile?: boolean;
}

/** Hairlines between the cells of the band: 2 columns (md), then 3 (xl). */
const BAND_RULES = [
  '',
  'md:border-s',
  'md:border-t xl:border-t-0 xl:border-s',
  'md:border-s md:border-t xl:border-s-0',
  'md:border-t xl:border-s',
  'md:border-s md:border-t',
];

/** The 6 key indicators of the executive summary (EX-D01). */
export function KpiGrid({ kpis, reference, labels, settings, onDetails, mobile = false }: Props) {
  const { tc, i18n } = useCodeT();
  const en = i18n.language === 'en';
  const driverLabel = (code: string | null) => {
    const d = settings.drivers.find((x) => x.code === code);
    return d ? (en ? d.labelEn : d.labelFr) : (code ?? '');
  };
  const labelOf = (kpi: Kpi) =>
    kpi.code === 'PER_UNIT'
      ? tc('kpis.PER_UNIT', {
          account: labels.account(kpi.account ?? '').replace(/^[^·]*·\s*/, ''),
          driver: driverLabel(kpi.driver).toLowerCase(),
        })
      : tc(`kpis.${kpi.code}`);
  return (
    <div
      className={
        mobile
          ? 'relative -mx-4 flex snap-x snap-mandatory gap-3 overflow-x-auto px-4 pb-2 md:hidden'
          : // The band: ink rules above and below, hairlines between cells.
            'hidden grid-cols-2 border-y border-rule-strong md:grid xl:grid-cols-3'
      }
      data-testid={mobile ? 'kpi-carousel' : 'kpi-grid'}
    >
      {kpis.map((kpi, i) => (
        <KpiCard
          key={kpi.code}
          className={
            mobile
              ? 'w-[78%] shrink-0 snap-start border-t border-rule-strong px-0'
              : `border-border ${BAND_RULES[i % BAND_RULES.length] ?? ''}`
          }
          label={labelOf(kpi)}
          value={formatKpiValue(kpi, kpi.compare)}
          exact={kpi.unit === 'MONEY' && kpi.compare !== null ? `${formatCents(kpi.compare)} MAD` : undefined}
          variance={formatKpiVariance(kpi)}
          variancePct={kpi.unit === 'PERCENT' ? undefined : formatBps(kpi.varianceBps, { signed: true })}
          favorable={kpi.favorable}
          up={(kpi.variance ?? 0) >= 0}
          budget={formatKpiValue(kpi, kpi.reference)}
          referenceLabel={reference}
          sparkActual={kpi.sparkCompare}
          sparkBudget={kpi.sparkReference}
          onDetails={() => onDetails(kpi)}
        />
      ))}
    </div>
  );
}
