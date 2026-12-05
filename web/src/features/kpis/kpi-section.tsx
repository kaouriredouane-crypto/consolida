import type { KpiSection as Section } from '@/backend/generated/KpiSection';
import type { KpiValue } from '@/backend/generated/KpiValue';
import type { Labels } from '@/features/consolidation/use-consolidation';
import { KpiCard } from '@/components/ui/kpi-card';
import { formatBps } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { formatKpi, formatKpiVariance } from './format';
import { KpiTargetLines } from './kpi-target';

interface Props {
  section: Section;
  reference: string;
  labels: Labels;
  /** Label of a driver (import list of the unavailable indicators). */
  driverLabel: (code: string) => string;
  onDetails: (kpi: KpiValue) => void;
  mobile: boolean;
}

/** One sector: its indicators as cards (carousel on mobile), then what cannot be computed. */
export function KpiSectionBlock({ section, reference, labels, driverLabel, onDetails, mobile }: Props) {
  const { t, tc } = useCodeT();
  const title = section.sector === 'ALL' ? t('sectorKpis.sections.ALL') : tc(`sectorsList.${section.sector}`);
  const titleId = `kpi-section-${section.sector}`;
  return (
    <section aria-labelledby={titleId} className="flex flex-col gap-4" data-testid={titleId}>
      <header className="flex flex-wrap items-baseline gap-x-3 gap-y-1">
        <h2 id={titleId} className="text-h2 font-semibold text-text">
          {title}
        </h2>
        <span className="text-small text-text-3">
          {t('sectorKpis.entities', { count: section.entities.length })}
        </span>
      </header>
      {section.kpis.length > 0 ? (
        <div
          className={
            mobile
              ? 'relative -mx-4 flex snap-x snap-mandatory gap-3 overflow-x-auto px-4 pb-2'
              : 'grid grid-cols-2 gap-6 xl:grid-cols-3'
          }
          data-testid={mobile ? `${titleId}-carousel` : `${titleId}-grid`}
        >
          {section.kpis.map((kpi) => (
            <KpiCard
              key={kpi.code}
              className={mobile ? 'w-[78%] shrink-0 snap-start' : ''}
              label={labels.kpi(kpi.code)}
              value={formatKpi(kpi, kpi.compare)}
              variance={formatKpiVariance(kpi)}
              variancePct={kpi.unit === 'PERCENT' ? undefined : formatBps(kpi.varianceBps, { signed: true })}
              favorable={kpi.favorable}
              up={(kpi.variance ?? 0) >= 0}
              budget={formatKpi(kpi, kpi.reference)}
              referenceLabel={reference}
              sparkActual={kpi.sparkCompare}
              sparkBudget={kpi.sparkReference}
              extra={<KpiTargetLines kpi={kpi} />}
              onDetails={() => onDetails(kpi)}
            />
          ))}
        </div>
      ) : null}
      {section.unavailable.length > 0 ? (
        <div
          className="rounded-md border border-dashed border-border bg-surface-2/40 px-4 py-3"
          data-testid={`${titleId}-unavailable`}
        >
          <h3 className="caption-label text-text-2">{t('sectorKpis.unavailableTitle')}</h3>
          <ul className="mt-2 flex flex-col gap-1 text-small text-text-2">
            {section.unavailable.map(([code, drivers]) => (
              <li key={code}>
                {t('sectorKpis.unavailable', {
                  kpi: labels.kpi(code),
                  drivers: drivers.map(driverLabel).join(', '),
                })}
              </li>
            ))}
          </ul>
        </div>
      ) : null}
    </section>
  );
}
