import { Link } from '@tanstack/react-router';
import { useState } from 'react';
import type { KpiValue } from '@/backend/generated/KpiValue';
import { EmptyState } from '@/components/ui/empty-state';
import { ErrorState } from '@/components/ui/error-state';
import { Skeleton } from '@/components/ui/skeleton';
import type { DashboardContext } from '@/features/dashboard/dashboard-gate';
import { DashboardPage } from '@/features/dashboard/dashboard-page';
import { EditableHeadline, useHeadlineText } from '@/features/dashboard/headline';
import { useSourceText } from '@/features/dashboard/source-note';
import { useKpiReport } from '@/features/dashboard/use-analytics';
import { titleKey } from '@/features/dashboard/use-dashboard';
import { useCodeT } from '@/lib/i18n-helpers';
import { useIsMobile } from '@/lib/use-media';
import { KpiFiche } from './kpi-fiche';
import { KpiResearch } from './kpi-research';
import { useRegisterExport } from '@/features/export/export-store';
import { useExportKit } from '@/features/export/kit';
import { kpisPage } from '@/features/export/pages/kpis';
import { KpiSectionBlock } from './kpi-section';

function KpisView({ ctx }: { ctx: DashboardContext }) {
  const { t, i18n } = useCodeT();
  const mobile = useIsMobile();
  const query = useKpiReport(ctx.request);
  const data = query.data;
  const headlineText = useHeadlineText(ctx.labels);
  const source = useSourceText(data?.sources, ctx.labels.version);
  const [open, setOpen] = useState<string | null>(null);
  const kit = useExportKit(ctx);
  useRegisterExport(
    data ? { page: 'KPIS', build: () => kpisPage(data, kit, titleKey('kpis', ctx.request), source) } : null,
  );
  const en = i18n.language === 'en';
  const driverLabel = (code: string) => {
    const d = ctx.view.settings.drivers.find((x) => x.code === code);
    return d ? (en ? d.labelEn : d.labelFr) : code;
  };
  const groupLabel = (code: string) => {
    const g = ctx.view.settings.kpiGroups.find((x) => x.code === code);
    return g ? (en ? g.labelEn : g.labelFr) : code;
  };

  if (query.isError) return <ErrorState onRetry={() => void query.refetch()} />;
  if (!data) {
    return (
      <div className="flex flex-col gap-4" data-testid="kpis-loading">
        <Skeleton className="h-16 w-full" />
        <div className="grid gap-6 md:grid-cols-3">
          {[0, 1, 2].map((i) => (
            <Skeleton key={i} className="h-44 w-full" />
          ))}
        </div>
      </div>
    );
  }
  const selected: KpiValue | null = data.sections.flatMap((s) => s.kpis).find((k) => k.code === open) ?? null;
  const empty = data.sections.every((s) => s.kpis.length === 0);
  return (
    <>
      <EditableHeadline
        generated={headlineText(data.headline)}
        titleKey={titleKey('kpis', ctx.request)}
        testId="kpis-headline"
      />
      <div className="flex justify-end">
        <KpiResearch sectors={data.sections.map((s) => s.sector)} canEdit={ctx.view.canEdit} />
      </div>
      {empty ? (
        <div className="rounded-md border border-border bg-surface shadow-card" data-testid="kpis-empty">
          <EmptyState title={t('sectorKpis.noneTitle')} body={t('sectorKpis.noneBody')} />
        </div>
      ) : null}
      {data.sections.map((section) => (
        <KpiSectionBlock
          key={section.sector}
          section={section}
          reference={data.reference}
          labels={ctx.labels}
          driverLabel={driverLabel}
          onDetails={(kpi) => setOpen(kpi.code)}
          mobile={mobile}
        />
      ))}
      {ctx.view.canEdit ? (
        <p className="text-small text-text-3" data-testid="kpis-editor-link">
          {t('sectorKpis.editorHint')}{' '}
          <Link to="/settings/kpi" className="font-medium text-accent hover:underline">
            {t('sectorKpis.editorLink')}
          </Link>
        </p>
      ) : null}
      <p className="text-caption text-text-3" data-testid="kpis-source">
        {source}
      </p>
      <KpiFiche
        kpi={selected}
        report={data}
        filters={ctx.request}
        custom={ctx.view.settings.customKpis.find((k) => k.code === open) ?? null}
        labels={ctx.labels}
        driverLabel={driverLabel}
        groupLabel={groupLabel}
        onClose={() => setOpen(null)}
      />
    </>
  );
}

/** D07 — Indicators of the KPI library (PRD EX-D07, EX-K01, EX-K02). */
export function KpisPage() {
  const { t } = useCodeT();
  return (
    <DashboardPage
      group="steering"
      nav="kpi"
      title={t('sectorKpis.title')}
      measure={t('sectorKpis.measure')}
      testId="kpis-page"
      noUnit
    >
      {(ctx) => <KpisView ctx={ctx} />}
    </DashboardPage>
  );
}
