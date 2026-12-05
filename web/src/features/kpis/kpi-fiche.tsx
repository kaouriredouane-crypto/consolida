import type { KpiReport } from '@/backend/generated/KpiReport';
import type { KpiValue } from '@/backend/generated/KpiValue';
import { TrendChart } from '@/components/charts/trend-chart';
import { SidePanel } from '@/components/ui/side-panel';
import type { Labels } from '@/features/consolidation/use-consolidation';
import { formatPeriod } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { formatKpi, formatKpiVariance } from './format';

interface Props {
  kpi: KpiValue | null;
  report: KpiReport;
  labels: Labels;
  driverLabel: (code: string) => string;
  groupLabel: (code: string) => string;
  onClose: () => void;
}

/** Card of an indicator: formula, reading, source, data read and monthly trend. */
export function KpiFiche({ kpi, report, labels, driverLabel, groupLabel, onClose }: Props) {
  const { t, tc, i18n } = useCodeT();
  if (!kpi) return null;
  const inputLabel = (input: string) => {
    const kind = input.slice(0, 1);
    const code = input.slice(2);
    if (kind === 'D') return t('sectorKpis.inputDriver', { driver: driverLabel(code) });
    if (kind === 'G') return t('sectorKpis.inputGroup', { group: groupLabel(code) });
    if (kind === 'A') return t('sectorKpis.inputAccount', { account: `${code} ${labels.account(code)}` });
    if (kind === 'S')
      return t('sectorKpis.inputBalance', { line: tc(`subtotals.${code}`, { defaultValue: code }) });
    return t('sectorKpis.inputLine', { line: labels.family(code) });
  };
  const unit = kpi.per ? tc(`kpiPer.${kpi.per}`) : '';
  const unitNote =
    kpi.unit === 'MONEY_PER_UNIT'
      ? t('sectorKpis.perUnit', { unit })
      : kpi.unit === 'QUANTITY' && kpi.per !== 'RATIO' && kpi.per !== 'COUNT'
        ? t('sectorKpis.inUnit', { unit })
        : null;
  const direction =
    kpi.direction === 'UP'
      ? t('sectorKpis.betterUp')
      : kpi.direction === 'DOWN'
        ? t('sectorKpis.betterDown')
        : t('sectorKpis.target');
  const row = (label: string, value: string, testId?: string) => (
    <div className="flex items-baseline justify-between gap-4 py-1.5">
      <dt className="text-small text-text-2">{label}</dt>
      <dd className="text-body font-medium tabular text-text" data-testid={testId}>
        {value}
      </dd>
    </div>
  );
  return (
    <SidePanel
      open
      onOpenChange={(open) => (open ? undefined : onClose())}
      title={tc(`kpiLibrary.${kpi.code}.label`)}
      description={t('sectorKpis.fiche')}
    >
      <div className="flex flex-col gap-6" data-testid="kpi-fiche">
        <dl className="divide-y divide-border">
          {row(labels.version(report.compare), formatKpi(kpi, kpi.compare), 'kpi-fiche-compare')}
          {row(labels.version(report.reference), formatKpi(kpi, kpi.reference))}
          {row(t('common.variance'), formatKpiVariance(kpi))}
        </dl>
        <section>
          <h3 className="caption-label text-text-2">{t('sectorKpis.formula')}</h3>
          <p className="mt-1 text-body text-text">{tc(`kpiLibrary.${kpi.code}.formula`)}</p>
          {unitNote ? <p className="mt-1 text-small text-text-3">{unitNote}</p> : null}
          <code
            className="mt-2 block break-words rounded-sm bg-surface-2 px-2 py-1.5 font-mono text-small text-text-2"
            aria-label={t('sectorKpis.formulaCode')}
            data-testid="kpi-fiche-formula"
          >
            {kpi.formula}
          </code>
        </section>
        <section>
          <h3 className="caption-label text-text-2">{t('sectorKpis.reading')}</h3>
          <p className="mt-1 text-body text-text">{tc(`kpiLibrary.${kpi.code}.reading`)}</p>
          <p className="mt-1 text-small text-text-3">{direction}</p>
        </section>
        <section>
          <h3 className="caption-label text-text-2">{t('sectorKpis.inputs')}</h3>
          <ul className="mt-1 flex flex-wrap gap-2">
            {kpi.inputs.map((input) => (
              <li key={input} className="rounded-sm bg-surface-2 px-2 py-0.5 text-small text-text-2">
                {inputLabel(input)}
              </li>
            ))}
          </ul>
        </section>
        {report.sparkPeriods.length > 1 ? (
          <section>
            <h3 className="caption-label text-text-2">{t('sectorKpis.trend')}</h3>
            <TrendChart
              periods={report.sparkPeriods.map((p) => formatPeriod(p, i18n.language, 'short'))}
              series={[
                { name: report.compare, values: kpi.sparkCompare, role: 'actual' },
                { name: report.reference, values: kpi.sparkReference, role: 'budget' },
              ]}
              format={(v) => formatKpi(kpi, v)}
              label={t('sectorKpis.trend')}
              className="mt-2 h-48"
            />
          </section>
        ) : null}
        <section>
          <h3 className="caption-label text-text-2">{t('sectorKpis.source')}</h3>
          <p className="mt-1 text-small text-text-2">{tc(`kpiLibrary.${kpi.code}.source`)}</p>
        </section>
      </div>
    </SidePanel>
  );
}
