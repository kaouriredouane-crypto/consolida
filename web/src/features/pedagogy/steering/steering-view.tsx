import { Presentation } from 'lucide-react';
import { useMemo, useState } from 'react';
import type { PedagogyOverview } from '@/backend/generated/PedagogyOverview';
import type { WorkbookKind } from '@/backend/generated/WorkbookKind';
import { Button } from '@/components/ui/button';
import { ChartFrame } from '@/components/ui/chart-frame';
import { SegmentedControl } from '@/components/ui/segmented-control';
import { ExportMenu } from '@/features/export/export-menu';
import { useRegisterExport } from '@/features/export/export-store';
import { pedagogySteeringPage } from '@/features/export/pages/pedagogy';
import { ShareMenu } from '@/features/share/share-menu';
import { Presenter } from '@/features/summary/presenter';
import { useCodeT } from '@/lib/i18n-helpers';
import type { SteeringTarget } from './alert-text';
import { AlertsPanel } from './alerts-panel';
import { ProfitTable } from './profit-table';
import { SteeringCover, SteeringKpis, useSteeringHeadline } from './steering-summary';

interface SteeringViewProps {
  data: PedagogyOverview;
  kind: WorkbookKind;
  canEdit: boolean;
  onOpen: (target: Exclude<SteeringTarget, null>) => void;
}

/** Steering of the teaching budget (v1.1): alerts centre, profitability, committee mode. */
export function SteeringView({ data, kind, canEdit, onOpen }: SteeringViewProps) {
  const { t, tc } = useCodeT();
  const [presenting, setPresenting] = useState(false);
  const [groups, setGroups] = useState<'recomputed' | 'current'>('recomputed');
  const overview = kind === 'STATISTICAL' ? data.statistical : data.nominal;
  const alerts = useMemo(() => data.alerts.filter((a) => a.method === kind), [data.alerts, kind]);
  const critical = alerts.filter((a) => a.severity === 'CRITICAL').length;
  const p = overview?.profitability ?? null;
  const headline = useSteeringHeadline(p, critical);
  const fileName = overview?.source.fileName ?? '';
  const methodLabel = tc(`pedagogy.methods.${kind}`);
  const entry = useMemo(
    () =>
      p
        ? {
            page: 'PEDAGOGY' as const,
            build: () =>
              pedagogySteeringPage({ profitability: p, alerts, headline, fileName, methodLabel }, tc),
          }
        : null,
    // `tc` changes with the language, like the texts it builds.
    // eslint-disable-next-line react-hooks/exhaustive-deps
    [p, alerts, headline, fileName, methodLabel],
  );
  useRegisterExport(entry);
  if (!overview || !p) return null;
  const source = t('pedagogy.steering.source', { file: fileName });
  const stat = kind === 'STATISTICAL';
  const subtitle = t(`pedagogy.steering.profit.subtitle.${groups}`);
  const groupsControl = (
    <SegmentedControl
      label={t('pedagogy.steering.profit.groups.label')}
      value={groups}
      options={(['recomputed', 'current'] as const).map((g) => ({
        value: g,
        label: t(`pedagogy.steering.profit.groups.${g}`),
      }))}
      onChange={setGroups}
      testId="steering-groups"
    />
  );

  const kpis = <SteeringKpis total={p.total} critical={critical} />;
  const alertsPanel = <AlertsPanel alerts={alerts} canEdit={canEdit} source={source} onOpen={onOpen} />;
  const programs = stat ? (
    <ChartFrame
      figure={t('pedagogy.steering.profit.kicker')}
      title={t('pedagogy.steering.profit.programsTitle')}
      subtitle={subtitle}
      source={source}
      actions={groupsControl}
    >
      <ProfitTable
        testId="steering-programs"
        groups={groups}
        rows={p.programs}
        total={p.total}
        head={t('pedagogy.steering.profit.col.program')}
        totalLabel={t('pedagogy.stat.pole')}
      />
    </ChartFrame>
  ) : null;
  const cohorts = (
    <ChartFrame
      figure={stat ? undefined : t('pedagogy.steering.profit.kicker')}
      title={t('pedagogy.steering.profit.cohortsTitle')}
      subtitle={subtitle}
      source={source}
      actions={stat ? undefined : groupsControl}
    >
      <ProfitTable
        testId="steering-cohorts"
        groups={groups}
        rows={p.cohorts}
        total={stat ? undefined : p.total}
        head={t('pedagogy.steering.profit.col.cohort')}
        totalLabel={t('pedagogy.steering.profit.total')}
      />
    </ChartFrame>
  );

  return (
    <div className="flex flex-col gap-6" data-testid="pedagogy-steering">
      <div className="flex flex-wrap items-center justify-end gap-3">
        <Button variant="secondary" onClick={() => setPresenting(true)} data-testid="steering-present">
          <Presentation aria-hidden="true" />
          {t('summary.present.button')}
        </Button>
        <ShareMenu />
        <ExportMenu />
      </div>
      <p
        data-testid="steering-headline"
        className="rounded-md border border-border bg-surface px-5 py-4 text-h2 font-semibold text-balance shadow-card"
      >
        {headline}
      </p>
      {kpis}
      {alertsPanel}
      {programs}
      {cohorts}
      {presenting ? (
        <Presenter
          onClose={() => setPresenting(false)}
          slides={[
            {
              key: 'cover',
              content: <SteeringCover headline={headline} total={p.total} method={methodLabel} />,
            },
            { key: 'kpis', content: kpis },
            { key: 'alerts', content: alertsPanel },
            ...(programs ? [{ key: 'programs', content: programs }] : []),
            { key: 'cohorts', content: cohorts },
          ]}
        />
      ) : null}
    </div>
  );
}
