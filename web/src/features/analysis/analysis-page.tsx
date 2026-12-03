import { useMemo, useState } from 'react';
import type { SettingsView } from '@/backend/generated/SettingsView';
import type { StructureView } from '@/backend/generated/StructureView';
import { EmptyState } from '@/components/ui/empty-state';
import { ErrorState } from '@/components/ui/error-state';
import { PageHeader } from '@/components/ui/page-header';
import { SegmentedControl } from '@/components/ui/segmented-control';
import { Skeleton } from '@/components/ui/skeleton';
import { CommentsPanel, type CommentCell } from '@/features/comments/comments-panel';
import { useComments } from '@/features/comments/use-comments';
import { useWarningText } from '@/features/consolidation/coverage-panel';
import { useLabels } from '@/features/consolidation/use-consolidation';
import { useInitialChoices } from '@/features/consolidation/use-initial-choices';
import { useSettings } from '@/features/settings/use-settings';
import { useCodeT } from '@/lib/i18n-helpers';
import { useAccess, useStructure } from '@/project/use-project';
import { useFilters } from '@/stores/filters';
import { AnalysisControls } from './analysis-controls';
import { KeyMessages } from './key-messages';
import { LandingTab } from './landing-tab';
import { singleEntity, toVarianceRequest, useVarianceReport, type AnalysisChoices } from './use-analysis';
import { VarianceTable } from './variance-table';

type Tab = 'variances' | 'landing';

interface ViewProps {
  view: SettingsView;
  structure: StructureView;
  initial: AnalysisChoices;
}

function AnalysisView({ view, structure, initial }: ViewProps) {
  const { t } = useCodeT();
  const { mode, unit, allocation } = useFilters();
  const labels = useLabels(view, structure);
  const warningText = useWarningText();
  const access = useAccess('COMMENT');
  const [choices, setChoices] = useState<AnalysisChoices>(initial);
  const [tab, setTab] = useState<Tab>('variances');
  const [cell, setCell] = useState<CommentCell | null>(null);
  const request = useMemo(() => toVarianceRequest(choices, mode, allocation), [choices, mode, allocation]);
  const report = useVarianceReport(request);
  const comments = useComments(choices.compare || null);
  const entity = singleEntity(choices.perimeter);
  const over = report.data?.rows.filter((r) => r.account !== null && r.overThreshold).length ?? 0;

  return (
    <div className="mx-auto flex max-w-[1280px] flex-col gap-6">
      <PageHeader
        breadcrumb={[t('nav.groups.steering'), t('nav.analysis')]}
        title={t('analysis.title')}
        subtitle={t('analysis.subtitle', { unit: t(`units.${unit}`) })}
      />
      <AnalysisControls view={view} structure={structure} value={choices} onChange={setChoices} />
      {view.settings.versions.length < 2 ? (
        <EmptyState title={t('analysis.noVersionTitle')} body={t('analysis.noVersionBody')} />
      ) : (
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
        </>
      )}
      <CommentsPanel cell={cell} onClose={() => setCell(null)} />
    </div>
  );
}

/** Variance analysis (PRD EX-A01 to EX-A05, EX-V04): variances, effects, landing. */
export function AnalysisPage() {
  const settings = useSettings();
  const structure = useStructure();
  const base = useInitialChoices(settings.data, structure.data);
  if (settings.isError || structure.isError) {
    return (
      <ErrorState
        onRetry={() => {
          void settings.refetch();
          void structure.refetch();
        }}
      />
    );
  }
  if (!settings.data || !structure.data || !base) {
    return (
      <div className="mx-auto max-w-[1280px]" data-testid="page-skeleton">
        <Skeleton className="h-9 w-96 max-w-full" />
        <Skeleton className="mt-8 h-32 w-full" />
        <Skeleton className="mt-6 h-80 w-full" />
      </div>
    );
  }
  const [compare = '', reference = ''] = base.versions;
  return (
    <AnalysisView
      view={settings.data}
      structure={structure.data}
      initial={{ perimeter: base.perimeter, from: base.from, to: base.to, compare, reference }}
    />
  );
}
