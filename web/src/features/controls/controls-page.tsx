import { Link } from '@tanstack/react-router';
import type { ControlsReport } from '@/backend/generated/ControlsReport';
import type { ControlStatus } from '@/backend/generated/ControlStatus';
import { Button } from '@/components/ui/button';
import { ErrorState } from '@/components/ui/error-state';
import { Skeleton } from '@/components/ui/skeleton';
import { StatusChip } from '@/components/ui/status-chip';
import type { DashboardContext } from '@/features/dashboard/dashboard-gate';
import { DashboardPage } from '@/features/dashboard/dashboard-page';
import { EditableHeadline, useHeadlineText } from '@/features/dashboard/headline';
import { useControlsReport } from '@/features/dashboard/use-analytics';
import { titleKey } from '@/features/dashboard/use-dashboard';
import { statusTone as workflowTone } from '@/features/versions/use-workflow';
import { formatAmount, formatInteger } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { useFilters } from '@/stores/filters';
import { CheckGrid } from './check-grid';
import { useRegisterExport } from '@/features/export/export-store';
import { useExportKit } from '@/features/export/kit';
import { controlsPage } from '@/features/export/pages/controls';
import { CoverageBlock, ReciprocityBlock, Section } from './data-sections';

const statusOf = (r: ControlsReport, code: string): ControlStatus =>
  r.checks.find((c) => c.code === code)?.status ?? 'OK';

function GoTo({ to, label }: { to: '/import' | '/versions' | '/analysis' | '/admin/audit'; label: string }) {
  return (
    <Button asChild size="sm" variant="ghost">
      <Link to={to}>{label}</Link>
    </Button>
  );
}

function ControlsView({ ctx }: { ctx: DashboardContext }) {
  const { t, tc } = useCodeT();
  const { unit } = useFilters();
  const query = useControlsReport(ctx.request);
  const data = query.data;
  const headlineText = useHeadlineText(ctx.labels);
  const kit = useExportKit(ctx);
  useRegisterExport(
    data
      ? {
          page: 'CONTROLS',
          build: (x) =>
            controlsPage(data, kit, titleKey('controls', ctx.request), t('export.controlsSource'), x),
        }
      : null,
  );
  if (query.isError) return <ErrorState onRetry={() => void query.refetch()} />;
  if (!data) {
    return (
      <div className="flex flex-col gap-4" data-testid="controls-loading">
        <Skeleton className="h-16 w-full" />
        <div className="grid gap-3 sm:grid-cols-2 lg:grid-cols-4">
          {Array.from({ length: 7 }, (_, i) => (
            <Skeleton key={i} className="h-20 w-full" />
          ))}
        </div>
      </div>
    );
  }
  const none = <p className="text-small text-text-2">{t('controls.none')}</p>;
  return (
    <>
      <EditableHeadline
        generated={headlineText(data.headline)}
        titleKey={titleKey('controls', ctx.request)}
        testId="controls-headline"
      />
      <CheckGrid checks={data.checks} />

      <Section code="RECIPROCITY" status={data.data.reciprocityStatus}>
        <ReciprocityBlock data={data.data} labels={ctx.labels} unit={unit} />
      </Section>
      <Section code="COVERAGE" status={data.data.coverageStatus}>
        <CoverageBlock data={data.data} labels={ctx.labels} unit={unit} />
      </Section>
      <Section
        code="TO_CLASSIFY"
        status={data.data.toClassifyStatus}
        action={<GoTo to="/import" label={t('controls.openImports')} />}
      >
        {data.data.toClassify.lines === 0 ? (
          none
        ) : (
          <p className="text-small text-text" data-testid="control-to-classify">
            {t('controls.toClassify', {
              count: formatInteger(data.data.toClassify.lines),
              value: formatAmount(data.data.toClassify.cents, unit),
            })}
          </p>
        )}
      </Section>
      <Section
        code="IMPORTS"
        status={statusOf(data, 'IMPORTS')}
        action={<GoTo to="/import" label={t('controls.openImports')} />}
      >
        {data.imports.length === 0 ? (
          none
        ) : (
          <ul className="divide-y divide-border/60 text-small" data-testid="control-imports">
            {data.imports.map((b) => (
              <li key={b.batch} className="flex flex-wrap items-center justify-between gap-2 py-2">
                <span className="font-medium text-text">
                  {t('controls.batch', { id: String(b.batch), file: b.fileName })}
                </span>
                <span className="text-text-2">
                  {tc(`controls.reasons.${b.reason}`, { count: formatInteger(b.count) })}
                </span>
              </li>
            ))}
          </ul>
        )}
      </Section>
      <Section
        code="VERSIONS"
        status={statusOf(data, 'VERSIONS')}
        action={<GoTo to="/versions" label={t('controls.openVersions')} />}
      >
        {data.versions.length === 0 ? (
          none
        ) : (
          <ul className="divide-y divide-border/60 text-small" data-testid="control-versions">
            {data.versions.map((v) => (
              <li key={v.version.code} className="flex flex-wrap items-center justify-between gap-2 py-2">
                <span className="font-medium text-text">
                  {v.version.code} · {v.version.label}
                </span>
                <StatusChip tone={workflowTone(v.status)}>{tc(`workflow.status.${v.status}`)}</StatusChip>
              </li>
            ))}
          </ul>
        )}
      </Section>
      <Section
        code="COMMENTS"
        status={statusOf(data, 'COMMENTS')}
        action={<GoTo to="/analysis" label={t('controls.openAnalysis')} />}
      >
        {data.missingComments.length === 0 ? (
          none
        ) : (
          <ul className="divide-y divide-border/60 text-small" data-testid="control-comments">
            {data.missingComments.map((p) => (
              <li key={p.entity} className="py-2">
                <span className="font-medium text-text">{ctx.labels.entity(p.entity)}</span>
                <span className="text-text-2"> · {p.accounts.map(ctx.labels.account).join(', ')}</span>
              </li>
            ))}
          </ul>
        )}
      </Section>
      <Section
        code="AUDIT"
        status={statusOf(data, 'AUDIT')}
        action={data.audit ? <GoTo to="/admin/audit" label={t('controls.openAudit')} /> : undefined}
      >
        <p className="text-small text-text" data-testid="control-audit">
          {!data.audit
            ? t('controls.auditUnavailable')
            : data.audit.intact
              ? t('controls.auditIntact', { count: formatInteger(data.audit.entries) })
              : t('controls.auditBroken', { seq: String(data.audit.firstBreak ?? '') })}
        </p>
      </Section>
    </>
  );
}

/** D09 — Controls and quality (PRD EX-D09). */
export function ControlsPage() {
  const { t } = useCodeT();
  return (
    <DashboardPage
      group="data"
      nav="controls"
      title={t('controls.title')}
      measure={t('controls.measure')}
      testId="controls-page"
      noUnit
    >
      {(ctx) => <ControlsView ctx={ctx} />}
    </DashboardPage>
  );
}
