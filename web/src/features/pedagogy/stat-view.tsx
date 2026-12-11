import { useCallback } from 'react';
import type { CohortRow } from '@/backend/generated/CohortRow';
import type { CurriculumRow } from '@/backend/generated/CurriculumRow';
import type { NatureRow } from '@/backend/generated/NatureRow';
import type { ProgramSummary } from '@/backend/generated/ProgramSummary';
import type { StatOverview } from '@/backend/generated/StatOverview';
import { BarChart } from '@/components/charts/bar-chart';
import { ChartFrame } from '@/components/ui/chart-frame';
import { formatCompact, formatInteger, formatMoney } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { DataTable, type Column } from './data-table';
import { CurriculumCompare } from './curriculum-compare';
import { count4, hours4, ppm } from './format';
import { ScenarioCompare } from './scenario-compare';
import { Stat } from './stat-card';
import { WarningsPanel } from './warnings-panel';

/** Statistical method (Santé layout): `06_Synthèse` recomputed by the engine. */
export function StatView({ data }: { data: StatOverview }) {
  const { t, tc } = useCodeT();
  const r = data.report;
  const pole = r.programs[r.programs.length - 1]?.indicators;
  const source = t('pedagogy.sourceLine', { file: data.source.fileName });
  const compact = useCallback((v: number) => formatCompact(v), []);
  if (!pole) return null;
  const programName = (p: ProgramSummary) => p.program ?? t('pedagogy.stat.pole');
  const programs: Column<ProgramSummary>[] = [
    { key: 'p', label: t('pedagogy.stat.col.program'), cell: programName },
    {
      key: 'n',
      label: t('pedagogy.stat.col.headcount'),
      numeric: true,
      cell: (p) => formatInteger(p.indicators.headcount),
    },
    {
      key: 'h',
      label: t('pedagogy.stat.col.hours'),
      numeric: true,
      cell: (p) => hours4(p.indicators.teachingHours),
    },
    {
      key: 'v',
      label: t('pedagogy.stat.col.vacations'),
      numeric: true,
      secondary: true,
      cell: (p) => formatCompact(p.indicators.vacations),
    },
    {
      key: 's',
      label: t('pedagogy.stat.col.internships'),
      numeric: true,
      secondary: true,
      cell: (p) => formatCompact(p.indicators.internships),
    },
    {
      key: 'r',
      label: t('pedagogy.stat.col.ras'),
      numeric: true,
      secondary: true,
      cell: (p) => formatCompact(p.indicators.ras),
    },
    {
      key: 'c',
      label: t('pedagogy.stat.col.cost'),
      numeric: true,
      cell: (p) => formatCompact(p.indicators.variableCost),
    },
    {
      key: 'e',
      label: t('pedagogy.stat.col.perStudent'),
      numeric: true,
      cell: (p) => formatMoney(p.indicators.costPerStudent),
    },
  ];
  const natures: Column<NatureRow>[] = [
    { key: 'n', label: t('pedagogy.stat.col.nature'), cell: (n) => tc(`pedagogy.stat.natures.${n.nature}`) },
    {
      key: 'v',
      label: t('pedagogy.stat.col.volume'),
      numeric: true,
      secondary: true,
      cell: (n) =>
        n.unit === 'NONE'
          ? '—'
          : `${n.unit === 'HOURS' ? hours4(n.volume) : `${count4(n.volume)} ${tc('pedagogy.stat.units.SESSIONS')}`}`,
    },
    { key: 'c', label: t('pedagogy.stat.col.cost'), numeric: true, cell: (n) => formatCompact(n.cost) },
    { key: 's', label: t('pedagogy.stat.col.share'), numeric: true, cell: (n) => ppm(n.sharePpm) },
  ];
  const cohorts: Column<CohortRow>[] = [
    { key: 'c', label: t('pedagogy.stat.col.cohort'), cell: (c) => c.cohort },
    { key: 'm', label: t('pedagogy.stat.col.curriculum'), secondary: true, cell: (c) => c.curriculum },
    {
      key: 'n',
      label: t('pedagogy.stat.col.headcount'),
      numeric: true,
      secondary: true,
      cell: (c) => formatInteger(c.headcount),
    },
    {
      key: 'h',
      label: t('pedagogy.stat.col.hours'),
      numeric: true,
      secondary: true,
      cell: (c) => hours4(c.teachingHours),
    },
    {
      key: '1',
      label: t('pedagogy.stat.col.s1'),
      numeric: true,
      secondary: true,
      cell: (c) => formatCompact(c.costS1),
    },
    {
      key: '2',
      label: t('pedagogy.stat.col.s2'),
      numeric: true,
      secondary: true,
      cell: (c) => formatCompact(c.costS2),
    },
    { key: 'y', label: t('pedagogy.stat.col.year'), numeric: true, cell: (c) => formatCompact(c.costYear) },
    {
      key: 'e',
      label: t('pedagogy.stat.col.perStudent'),
      numeric: true,
      cell: (c) => formatMoney(c.perStudent),
    },
  ];
  const curricula: Column<CurriculumRow>[] = [
    { key: 'm', label: t('pedagogy.stat.col.curriculum'), cell: (c) => c.curriculum },
    {
      key: 'n',
      label: t('pedagogy.stat.col.headcount'),
      numeric: true,
      cell: (c) => formatInteger(c.headcount),
    },
    { key: 'h', label: t('pedagogy.stat.col.hours'), numeric: true, cell: (c) => hours4(c.teachingHours) },
    { key: 'c', label: t('pedagogy.stat.col.cost'), numeric: true, cell: (c) => formatCompact(c.cost) },
    {
      key: 'e',
      label: t('pedagogy.stat.col.perStudent'),
      numeric: true,
      cell: (c) => formatMoney(c.perStudent),
    },
    { key: 's', label: t('pedagogy.stat.col.share'), numeric: true, cell: (c) => ppm(c.sharePpm) },
  ];
  const chartNatures = r.natures.filter((n) => n.cost > 0);
  return (
    <div className="flex flex-col gap-6">
      <p
        data-testid="pedagogy-headline"
        className="rounded-md border border-border bg-surface px-5 py-4 text-h2 font-semibold text-balance shadow-card"
      >
        {t('pedagogy.stat.headline', {
          perStudent: formatMoney(pole.costPerStudent),
          ras: ppm(pole.rasWeightPpm),
        })}
      </p>
      <div
        className="grid grid-cols-2 gap-4 md:grid-cols-3 min-[87.5rem]:grid-cols-6"
        data-testid="pedagogy-kpis"
      >
        <Stat label={t('pedagogy.stat.kpi.headcount')} value={formatInteger(pole.headcount)} />
        <Stat label={t('pedagogy.stat.kpi.hours')} value={hours4(pole.teachingHours)} />
        <Stat
          label={t('pedagogy.stat.kpi.cost')}
          value={formatCompact(pole.variableCost)}
          exact={formatMoney(pole.variableCost)}
        />
        <Stat label={t('pedagogy.stat.kpi.perStudent')} value={formatMoney(pole.costPerStudent)} />
        <Stat label={t('pedagogy.stat.kpi.vacShare')} value={ppm(pole.vacSharePpm)} />
        <Stat label={t('pedagogy.stat.kpi.internshipWeight')} value={ppm(pole.internshipWeightPpm)} />
      </div>
      <ChartFrame
        figure={t('common.figure', { n: 1 })}
        title={t('pedagogy.stat.programsTitle')}
        subtitle={t('pedagogy.stat.programsSubtitle', { scenario: r.scenario })}
        source={source}
      >
        <DataTable
          testId="stat-programs"
          columns={programs}
          rows={r.programs.slice(0, -1)}
          total={r.programs[r.programs.length - 1]}
          rowKey={(p) => p.program ?? ''}
        />
      </ChartFrame>
      <ScenarioCompare scenarios={data.scenarios} source={source} />
      <div className="grid grid-cols-1 gap-6 xl:grid-cols-2">
        <ChartFrame
          figure={t('common.figure', { n: 2 })}
          title={t('pedagogy.stat.naturesTitle')}
          subtitle={t('pedagogy.stat.naturesSubtitle')}
          source={source}
        >
          <BarChart
            className="h-64"
            horizontal
            label={t('pedagogy.stat.naturesTitle')}
            categories={chartNatures.map((n) => tc(`pedagogy.stat.natures.${n.nature}`))}
            format={compact}
            series={[
              { name: t('pedagogy.stat.col.cost'), values: chartNatures.map((n) => n.cost), color: 0 },
            ]}
          />
          <DataTable
            testId="stat-natures"
            columns={natures}
            rows={r.natures}
            rowKey={(n) => n.nature}
            minWidth={360}
          />
        </ChartFrame>
        <ChartFrame
          className="xl:self-start"
          figure={t('common.figure', { n: 3 })}
          title={t('pedagogy.stat.curriculaTitle')}
          subtitle={t('pedagogy.stat.naturesSubtitle')}
          source={source}
        >
          <DataTable
            testId="stat-curricula"
            columns={curricula}
            rows={r.curricula}
            rowKey={(c) => c.curriculum}
            minWidth={360}
          />
        </ChartFrame>
      </div>
      <CurriculumCompare curricula={data.curricula} source={source} />
      <ChartFrame
        figure={t('common.figure', { n: 4 })}
        title={t('pedagogy.stat.cohortsTitle')}
        subtitle={t('pedagogy.stat.cohortsSubtitle')}
        source={source}
      >
        <DataTable testId="stat-cohorts" columns={cohorts} rows={r.cohorts} rowKey={(c) => c.cohort} />
      </ChartFrame>
      <WarningsPanel warnings={r.warnings} source={source} />
    </div>
  );
}
