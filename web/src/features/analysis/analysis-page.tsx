import { useMemo, useState } from 'react';
import { EmptyState } from '@/components/ui/empty-state';
import { ErrorState } from '@/components/ui/error-state';
import { SegmentedControl } from '@/components/ui/segmented-control';
import { Skeleton } from '@/components/ui/skeleton';
import { CommentsPanel, type CommentCell } from '@/features/comments/comments-panel';
import { useComments } from '@/features/comments/use-comments';
import { useWarningText } from '@/features/consolidation/coverage-panel';
import type { DashboardContext } from '@/features/dashboard/dashboard-gate';
import { DashboardPage } from '@/features/dashboard/dashboard-page';
import { useCodeT } from '@/lib/i18n-helpers';
import { useAccess } from '@/project/use-project';
import { useFilters } from '@/stores/filters';
import { KeyMessages } from './key-messages';
import { LandingTab } from './landing-tab';
import { singleEntity, toVarianceRequest, useVarianceReport, type AnalysisChoices } from './use-analysis';
import { VarianceTable } from './variance-table';

type Tab = 'variances' | 'landing';

function AnalysisView({ ctx }: { ctx: DashboardContext }) {
  const { t } = useCodeT();
  const { unit } = useFilters();
  const { view, structure, labels } = ctx;
  const warningText = useWarningText();
  const access = useAccess('COMMENT');
  const [tab, setTab] = useState<Tab>('variances');
  const [cell, setCell] = useState<CommentCell | null>(null);
  // The common filters (EX-D00) drive the page.
  const choices: AnalysisChoices = useMemo(
    () => ({
      perimeter: ctx.resolved.perimeter,
      from: ctx.request.from,
      to: ctx.request.to,
      reference: ctx.request.reference,
      compare: ctx.request.compare,
      alignment: ctx.request.alignment,
    }),
    [ctx.resolved.perimeter, ctx.request],
  );
  const request = useMemo(
    () =>
      toVarianceRequest(
        choices,
        ctx.request.mode === 'CONSOLIDATED' ? 'consolidated' : 'aggregated',
        ctx.request.allocation,
      ),
    [choices, ctx.request.mode, ctx.request.allocation],
  );
  const report = useVarianceReport(request);
  const comments = useComments(choices.compare || null);
  const entity = singleEntity(choices.perimeter);
  const over = report.data?.rows.filter((r) => r.account !== null && r.overThreshold).length ?? 0;

  return (
    <>
      <div className="-mx-1 flex max-w-full flex-wrap items-center justify-between gap-3 overflow-x-auto px-1 pb-1">
        <SegmentedControl<Tab>
          label={t('analysis.tabs.label')}
          value={tab}
          onChange={setTab}
          testId="analysis-tabs"
          options={[
            { value: 'variances', label: t('analysis.tabs.variances') },
            { value: 'landing', label: t('analysis.tabs.landing') },
          ]}
        />
        {tab === 'variances' && report.data ? (
          <p className="text-small text-text-2" data-testid="over-count">
            {t('analysis.overCount', { count: over })}
          </p>
        ) : null}
      </div>
      {tab === 'landing' ? (
        <LandingTab view={view} structure={structure} choices={choices} labels={labels} unit={unit} />
      ) : !request ? (
        <EmptyState title={t('analysis.sameVersion')} body={t('analysis.emptyBody')} />
      ) : report.isError ? (
        <ErrorState onRetry={() => void report.refetch()} />
      ) : !report.data ? (
        <div className="flex flex-col gap-1.5" data-testid="analysis-loading">
          {Array.from({ length: 10 }, (_, i) => (
            <Skeleton key={i} className="h-9 w-full" />
          ))}
        </div>
      ) : report.data.rows.length === 0 ? (
        <EmptyState title={t('analysis.emptyTitle')} body={t('analysis.emptyBody')} />
      ) : (
        <div className="grid gap-6 xl:grid-cols-[1fr_320px]">
          <div className="flex min-w-0 flex-col gap-3">
            {report.data.warnings.map((w, i) => (
              <p
                key={i}
                role="status"
                className="rounded-md bg-warning/10 px-3 py-2 text-small text-warning-text"
              >
                {warningText(w)}
              </p>
            ))}
            <VarianceTable
              report={report.data}
              view={view}
              labels={labels}
              unit={unit}
              entity={entity}
              comments={comments.data ?? []}
              canComment={access !== 'DENIED'}
              onComment={(account) =>
                entity &&
                setCell({
                  version: report.data.compare,
                  entity,
                  account,
                  accountLabel: labels.account(account),
                  entityLabel: labels.entity(entity),
                })
              }
            />
            {!entity ? <p className="text-caption text-text-3">{t('analysis.commentHint')}</p> : null}
          </div>
          <KeyMessages comments={comments.data ?? []} version={report.data.compare} labels={labels} />
        </div>
      )}
      <CommentsPanel cell={cell} onClose={() => setCell(null)} />
    </>
  );
}

/** Variance analysis (PRD EX-A01 to EX-A05, EX-V04) on the common filters. */
export function AnalysisPage() {
  const { t } = useCodeT();
  return (
    <DashboardPage
      group="steering"
      nav="analysis"
      title={t('analysis.title')}
      measure={t('analysis.measure')}
      testId="analysis-page"
    >
      {(ctx) => <AnalysisView ctx={ctx} />}
    </DashboardPage>
  );
}
