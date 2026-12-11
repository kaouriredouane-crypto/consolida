import type { NomFilter } from '@/backend/generated/NomFilter';
import type { NomOverview } from '@/backend/generated/NomOverview';
import { ChartFrame } from '@/components/ui/chart-frame';
import { formatCompact, formatMoney, formatSignedCompact } from '@/lib/format';
import { figureCounter } from '@/lib/figures';
import { useCodeT } from '@/lib/i18n-helpers';
import { decimal4, hours4, ppm } from './format';
import {
  CohortCostTable,
  columnLabel,
  CompareTable,
  NatureCostTable,
  PermanentsTable,
  VacatairesTable,
} from './nominal-tables';
import { Stat } from './stat-card';
import { WarningsPanel } from './warnings-panel';

interface Props {
  data: NomOverview;
  filter: NomFilter;
  onFilter: (f: NomFilter) => void;
}

const selectClass =
  'h-9 rounded-sm border border-border bg-surface px-3 text-small text-text focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent';

/** Nominative method (Architecture layout): `DASHBOARD` and `COÛT PÉDAGOGIQUE`. */
export function NominalView({ data, filter, onFilter }: Props) {
  const { t, locale } = useCodeT();
  const fig = figureCounter(t);
  const d = data.dashboard;
  const source = t('pedagogy.sourceLine', { file: data.source.fileName });
  const prorata = data.costs.columns.find((c) => c.kind === 'PRORATA');
  const scenarios = data.costs.columns.filter((c) => c.kind === 'SCENARIO');
  const best = scenarios[0];
  const max = Math.max(1, ...data.costs.columns.map((c) => c.fullCost));
  return (
    <div className="flex flex-col gap-6">
      <div className="flex flex-wrap items-end gap-4" data-testid="nom-filters">
        <label className="flex flex-col gap-1 text-caption text-text-3">
          {t('pedagogy.nom.filters.cohort')}
          <select
            className={selectClass}
            data-testid="nom-filter-cohort"
            value={filter.year ?? ''}
            onChange={(e) => onFilter({ ...filter, year: e.target.value ? Number(e.target.value) : null })}
          >
            <option value="">{t('pedagogy.nom.filters.all')}</option>
            {data.cohorts
              .filter((c) => c.active)
              .map((c) => (
                <option key={c.year} value={c.year}>
                  {c.label}
                </option>
              ))}
          </select>
        </label>
        <label className="flex flex-col gap-1 text-caption text-text-3">
          {t('pedagogy.nom.filters.semester')}
          <select
            className={selectClass}
            data-testid="nom-filter-semester"
            value={filter.semester ?? ''}
            onChange={(e) =>
              onFilter({ ...filter, semester: e.target.value ? Number(e.target.value) : null })
            }
          >
            <option value="">{t('pedagogy.nom.filters.allSemesters')}</option>
            {data.semesters.map((s) => (
              <option key={s} value={s}>
                {t('pedagogy.nom.filters.semesterN', { n: s })}
              </option>
            ))}
          </select>
        </label>
      </div>
      <p
        data-testid="pedagogy-headline"
        className="rounded-md border border-border bg-surface px-5 py-4 text-h2 font-semibold text-balance shadow-card"
      >
        {t('pedagogy.nom.headline', {
          cost: formatCompact(d.cash.cost),
          perStudent: formatMoney(d.cash.costPerStudent),
          share: ppm(d.cash.permHoursSharePpm),
          target: ppm(d.cash.targetPpm),
        })}
      </p>
      <div
        className="grid grid-cols-2 gap-4 md:grid-cols-3 min-[87.5rem]:grid-cols-6"
        data-testid="pedagogy-kpis"
      >
        <Stat label={t('pedagogy.nom.rows.hours')} value={hours4(d.cash.hours)} />
        <Stat
          label={t('pedagogy.nom.cash')}
          value={formatCompact(d.cash.cost)}
          exact={formatMoney(d.cash.cost)}
        />
        <Stat
          label={t('pedagogy.nom.valued')}
          value={formatCompact(d.valued.cost)}
          exact={formatMoney(d.valued.cost)}
        />
        <Stat label={t('pedagogy.nom.rows.costPerStudent')} value={formatMoney(d.cash.costPerStudent)} />
        <Stat label={t('pedagogy.nom.fte')} value={decimal4(d.service.fte, locale)} />
        <Stat label={t('pedagogy.nom.supervision')} value={decimal4(d.service.supervision, locale)} />
      </div>
      <div className="grid grid-cols-1 gap-6 xl:grid-cols-12">
        <ChartFrame
          figure={fig()}
          className="xl:col-span-7"
          title={t('pedagogy.nom.compareTitle')}
          subtitle={t('pedagogy.nom.compareSubtitle')}
          source={source}
        >
          <CompareTable cash={d.cash} valued={d.valued} />
        </ChartFrame>
        <div className="flex flex-col gap-6 xl:col-span-5">
          <ChartFrame
            figure={fig()}
            title={
              best && prorata
                ? t(best.gap > 0 ? 'pedagogy.nom.scenariosTitleUp' : 'pedagogy.nom.scenariosTitle', {
                    rate: formatMoney(best.rateCents ?? 0),
                    amount: formatCompact(Math.abs(best.gap)),
                  })
                : t('pedagogy.nom.costsTitle')
            }
            subtitle={t('pedagogy.nom.scenariosSubtitle')}
            source={source}
          >
            <ul className="flex flex-col gap-2.5" data-testid="scenarios">
              {data.costs.columns.map((c, i) => (
                <li key={`${c.kind}-${i}`}>
                  <div className="flex items-baseline justify-between gap-3 text-small">
                    <span className={c.kind === 'PRORATA' ? 'font-semibold' : 'text-text-2'}>
                      {columnLabel(t, c)}
                    </span>
                    <span className="tabular">
                      <span className="font-semibold">{formatCompact(c.fullCost)}</span>
                      {c.kind === 'SCENARIO' ? (
                        <span className={c.gap <= 0 ? 'ms-2 text-positive-text' : 'ms-2 text-negative'}>
                          {formatSignedCompact(c.gap)}
                        </span>
                      ) : null}
                    </span>
                  </div>
                  <div className="mt-1 h-2 rounded-full bg-surface-2">
                    <div
                      className={
                        c.kind === 'PRORATA'
                          ? 'h-full rounded-full bg-accent'
                          : 'h-full rounded-full bg-text-3/60'
                      }
                      style={{ width: `${(c.fullCost * 100) / max}%` }}
                    />
                  </div>
                </li>
              ))}
            </ul>
          </ChartFrame>
          {prorata ? (
            <ChartFrame
              figure={fig()}
              title={t('pedagogy.nom.costsTitle')}
              subtitle={t('pedagogy.nom.costsSubtitle')}
              source={source}
            >
              <CohortCostTable column={prorata} />
            </ChartFrame>
          ) : null}
        </div>
      </div>
      <ChartFrame
        figure={fig()}
        title={t('pedagogy.nom.permanentsTitle')}
        subtitle={t('pedagogy.nom.permanentsSubtitle')}
        source={source}
      >
        {data.permanents.length > 0 ? (
          <PermanentsTable rows={data.permanents} />
        ) : (
          <p className="text-small text-text-3" data-testid="nom-restricted">
            {t('pedagogy.nom.restricted')}
          </p>
        )}
      </ChartFrame>
      <div className="grid grid-cols-1 gap-6 xl:grid-cols-12">
        <ChartFrame
          figure={fig()}
          className={data.vacataires.length > 0 ? 'xl:col-span-5' : 'xl:col-span-12'}
          title={t('pedagogy.nom.naturesTitle')}
          subtitle={t('pedagogy.nom.naturesSubtitle')}
          source={source}
        >
          <NatureCostTable rows={d.natures} />
        </ChartFrame>
        {data.vacataires.length > 0 ? (
          <ChartFrame
            figure={fig()}
            className="xl:col-span-7"
            title={t('pedagogy.nom.vacatairesTitle')}
            subtitle={t('pedagogy.nom.vacatairesSubtitle')}
            source={source}
          >
            <VacatairesTable rows={data.vacataires} />
          </ChartFrame>
        ) : null}
      </div>
      <WarningsPanel warnings={d.warnings} source={source} />
    </div>
  );
}
