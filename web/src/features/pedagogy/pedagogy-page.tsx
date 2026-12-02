import { FlaskConical } from 'lucide-react';
import { useCallback } from 'react';
import type { PedagogyView } from '@/backend/generated/PedagogyView';
import { BarChart } from '@/components/charts/bar-chart';
import { DemoDataBanner } from '@/components/demo-data-banner';
import { DemoGate } from '@/components/demo-gate';
import { ChartFrame } from '@/components/ui/chart-frame';
import { PageHeader } from '@/components/ui/page-header';
import { Skeleton } from '@/components/ui/skeleton';
import { StatusChip } from '@/components/ui/status-chip';
import {
  formatAmount,
  formatBps,
  formatCompact,
  formatHours,
  formatInteger,
  formatMoney,
  formatSignedCompact,
} from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { CohortsTable, TypesTable } from './tables';

function Stat({ label, value }: { label: string; value: string }) {
  return (
    <div className="rounded-md border border-border bg-surface px-4 py-3 shadow-card">
      <p className="caption-label truncate text-text-3">{label}</p>
      <p className="mt-1 text-h1 font-semibold tracking-tight tabular">{value}</p>
    </div>
  );
}

function PedagogyContent({ view, programName }: { view: PedagogyView; programName: string }) {
  const { t, tc } = useCodeT();
  const tot = view.totals;
  const hoursFmt = useCallback((v: number) => formatHours(v), []);
  const mmad = useCallback((v: number) => formatAmount(v, 'MMAD'), []);
  const semi = view.scenarios.find((s) => s.code === 'SEMI_PERMANENT_300');
  const newC = view.curricula.find((c) => c.curriculum === 'NEW');
  const oldC = view.curricula.find((c) => c.curriculum === 'OLD');
  const appNew = newC?.byType.find((x) => x.sessionType === 'APP')?.hours ?? 0;
  const types = ['CM', 'TD', 'TP', 'APP'] as const;
  const hoursOf = (c: typeof newC, ty: string) => c?.byType.find((x) => x.sessionType === ty)?.hours ?? 0;
  const source = `${t('common.sourceDemo')} · ${t('common.simulated')}`;

  return (
    <div className="mx-auto flex max-w-[1280px] flex-col gap-6">
      <PageHeader
        breadcrumb={[t('nav.groups.business'), t('nav.pedagogy')]}
        title={t('pedagogy.title')}
        subtitle={t('pedagogy.subtitle')}
        badge={<StatusChip tone="warning">{t('common.simulated')}</StatusChip>}
      />
      <DemoDataBanner />
      <p className="flex items-center gap-2 rounded-sm bg-warning/10 px-4 py-2.5 text-small text-warning-text">
        <FlaskConical className="size-4 shrink-0" aria-hidden="true" />
        {t('pedagogy.simulatedHint')}
      </p>
      <p
        data-testid="pedagogy-headline"
        className="rounded-md border border-border bg-surface px-5 py-4 text-h2 font-semibold text-balance shadow-card"
      >
        {t('pedagogy.headline', {
          perStudent: formatMoney(tot.costPerStudent),
          hours: formatHours(tot.hours),
        })}
      </p>
      <div className="grid grid-cols-2 gap-4 md:grid-cols-3 xl:grid-cols-6">
        <Stat label={t('pedagogy.kpi.headcount')} value={formatInteger(tot.headcount)} />
        <Stat label={t('pedagogy.kpi.hours')} value={formatHours(tot.hours)} />
        <Stat label={t('pedagogy.kpi.hoursPerStudent')} value={formatHours(tot.hoursPerStudent)} />
        <Stat label={t('pedagogy.kpi.totalCost')} value={formatCompact(tot.totalCost)} />
        <Stat label={t('pedagogy.kpi.costPerStudent')} value={formatMoney(tot.costPerStudent)} />
        <Stat label={t('pedagogy.kpi.vacataireShare')} value={formatBps(tot.vacataireShareBps)} />
      </div>
      <div className="grid grid-cols-1 gap-6 xl:grid-cols-12">
        <ChartFrame
          className="xl:col-span-7"
          title={t('pedagogy.volumesTitle')}
          subtitle={t('pedagogy.volumesSubtitle')}
          source={source}
        >
          <BarChart
            className="h-64"
            label={t('pedagogy.volumesTitle')}
            categories={types.map((ty) => tc(`pedagogy.sessionTypes.${ty}`))}
            format={hoursFmt}
            showLegend
            series={[
              {
                name: t('pedagogy.permanents'),
                values: types.map(
                  (ty) => view.byType.find((x) => x.sessionType === ty)?.hoursPermanents ?? 0,
                ),
                color: 0,
                stack: 'h',
              },
              {
                name: t('pedagogy.vacataires'),
                values: types.map(
                  (ty) => view.byType.find((x) => x.sessionType === ty)?.hoursVacataires ?? 0,
                ),
                color: 1,
                stack: 'h',
              },
            ]}
          />
          <TypesTable view={view} />
        </ChartFrame>
        <div className="flex flex-col gap-6 xl:col-span-5">
          <ChartFrame
            title={t('pedagogy.scenariosTitle', {
              amount: formatCompact(Math.abs(semi?.deltaVsCentral ?? 0)),
            })}
            subtitle={t('pedagogy.scenariosSubtitle')}
            source={source}
          >
            <ul className="flex flex-col gap-2.5" data-testid="scenarios">
              {view.scenarios.map((s) => {
                const max = Math.max(...view.scenarios.map((x) => x.totals.totalCost));
                const central = s.code === 'CENTRAL';
                return (
                  <li key={s.code}>
                    <div className="flex items-baseline justify-between gap-3 text-small">
                      <span className={central ? 'font-semibold' : 'text-text-2'}>
                        {tc(`pedagogy.scenarios.${s.code}`)}
                      </span>
                      <span className="tabular">
                        <span className="font-semibold">{mmad(s.totals.totalCost)} M</span>
                        {central ? null : (
                          <span
                            className={
                              s.deltaVsCentral <= 0 ? 'ms-2 text-positive-text' : 'ms-2 text-negative'
                            }
                          >
                            {formatSignedCompact(s.deltaVsCentral)}
                          </span>
                        )}
                      </span>
                    </div>
                    <div className="mt-1 h-2 rounded-full bg-surface-2">
                      <div
                        className={
                          central ? 'h-full rounded-full bg-accent' : 'h-full rounded-full bg-text-3/60'
                        }
                        style={{ width: `${(s.totals.totalCost * 100) / max}%` }}
                      />
                    </div>
                  </li>
                );
              })}
            </ul>
          </ChartFrame>
          <ChartFrame
            title={t('pedagogy.curriculumTitle', { hours: formatHours(appNew) })}
            subtitle={t('pedagogy.curriculumSubtitle')}
            source={source}
          >
            <BarChart
              className="h-52"
              label={t('pedagogy.curriculumTitle', { hours: formatHours(appNew) })}
              categories={types.map((ty) => ty)}
              format={hoursFmt}
              showLegend
              series={[
                {
                  name: tc('pedagogy.curricula.OLD'),
                  values: types.map((ty) => hoursOf(oldC, ty)),
                  color: 'muted',
                },
                {
                  name: tc('pedagogy.curricula.NEW'),
                  values: types.map((ty) => hoursOf(newC, ty)),
                  color: 0,
                },
              ]}
            />
          </ChartFrame>
        </div>
      </div>
      <ChartFrame title={t('pedagogy.cohortsTitle')} subtitle={t('pedagogy.subtitle')} source={source}>
        <CohortsTable view={view} programName={programName} />
      </ChartFrame>
    </div>
  );
}

/** Teaching budget, programme view (DESIGN §7, screen 4). */
export function PedagogyPage() {
  return (
    <DemoGate skeleton={<Skeleton className="mx-auto h-[720px] max-w-[1280px] rounded-md" />}>
      {(data, lookup) => (
        <PedagogyContent view={data.pedagogy} programName={lookup.buName(data.pedagogy.programBuCode)} />
      )}
    </DemoGate>
  );
}
