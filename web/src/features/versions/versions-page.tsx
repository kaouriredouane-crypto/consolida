import { useState, type ReactNode } from 'react';
import type { SettingsView } from '@/backend/generated/SettingsView';
import type { StructureView } from '@/backend/generated/StructureView';
import type { VersionState } from '@/backend/generated/VersionState';
import type { Version } from '@/backend/generated/Version';
import { EmptyAction } from '@/components/ui/empty-action';
import { EmptyState } from '@/components/ui/empty-state';
import { ErrorState } from '@/components/ui/error-state';
import { PageHeader } from '@/components/ui/page-header';
import { Skeleton } from '@/components/ui/skeleton';
import { StatusChip } from '@/components/ui/status-chip';
import { CommentsPanel, type CommentCell } from '@/features/comments/comments-panel';
import { useLabels } from '@/features/consolidation/use-consolidation';
import { useSettings } from '@/features/settings/use-settings';
import { cn } from '@/lib/cn';
import { useCodeT } from '@/lib/i18n-helpers';
import { useStructure } from '@/project/use-project';
import { DuplicateDialog, UnlockDialog } from './version-dialogs';
import { VersionDetail } from './version-detail';
import { statusTone, useVersionsOverview } from './use-workflow';

interface ViewProps {
  states: VersionState[];
  view: SettingsView;
  structure: StructureView;
  header: ReactNode;
}

function VersionsView({ states, view, structure, header }: ViewProps) {
  const { t, tc } = useCodeT();
  const labels = useLabels(view, structure);
  const [code, setCode] = useState<string | null>(null);
  const [cell, setCell] = useState<CommentCell | null>(null);
  const [unlocking, setUnlocking] = useState<Version | null>(null);
  const [duplicating, setDuplicating] = useState<Version | null>(null);
  const sorted = [...states].sort(
    (a, b) => b.version.fiscalYear - a.version.fiscalYear || a.version.code.localeCompare(b.version.code),
  );
  const current =
    sorted.find((s) => s.version.code === code) ??
    sorted.find((s) => s.version.kind === 'REALISE') ??
    sorted[0];
  return (
    <div className="mx-auto flex max-w-[1280px] flex-col gap-6">
      {header}
      {!current ? (
        <EmptyState
          title={t('workflow.emptyTitle')}
          body={t('workflow.emptyBody')}
          action={<EmptyAction kind="versions" />}
        />
      ) : (
        <>
          <div
            role="listbox"
            aria-label={t('workflow.versions')}
            className="grid gap-3 sm:grid-cols-2 lg:grid-cols-4"
            data-testid="workflow-versions"
          >
            {sorted.map((s) => {
              const on = s.version.code === current.version.code;
              return (
                <button
                  key={s.version.code}
                  type="button"
                  role="option"
                  aria-selected={on}
                  onClick={() => setCode(s.version.code)}
                  data-testid={`workflow-version-${s.version.code}`}
                  className={cn(
                    'flex flex-col items-start gap-2 rounded-md border bg-surface p-4 text-start shadow-card transition-colors duration-150 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent',
                    on ? 'border-accent ring-1 ring-accent' : 'border-border hover:border-text-3',
                  )}
                >
                  <span className="flex w-full items-center justify-between gap-2">
                    <span className="font-mono text-small font-semibold text-text">{s.version.code}</span>
                    <StatusChip tone={statusTone(s.status)}>{tc(`workflow.status.${s.status}`)}</StatusChip>
                  </span>
                  <span className="text-body font-medium text-text">{s.version.label}</span>
                  <span className="text-caption text-text-3">
                    {tc(`settings.versions.kinds.${s.version.kind}`)} · {s.version.fiscalYear}
                  </span>
                </button>
              );
            })}
          </div>
          {current.entities.length === 0 ? (
            <EmptyState title={t('workflow.noEntityTitle')} body={t('workflow.emptyBody')} />
          ) : (
            <VersionDetail
              key={current.version.code}
              state={current}
              labels={labels}
              onComment={setCell}
              onUnlock={() => setUnlocking(current.version)}
              onDuplicate={() => setDuplicating(current.version)}
            />
          )}
        </>
      )}
      <CommentsPanel cell={cell} onClose={() => setCell(null)} />
      <UnlockDialog version={unlocking} onClose={() => setUnlocking(null)} />
      <DuplicateDialog version={duplicating} onClose={() => setDuplicating(null)} />
    </div>
  );
}

/** Version workflow (PRD EX-V02, EX-V03): statuses, lock, duplication. */
export function VersionsWorkflowPage() {
  const { t } = useCodeT();
  const overview = useVersionsOverview();
  const settings = useSettings();
  const structure = useStructure();
  const header = (
    <PageHeader
      breadcrumb={[t('nav.groups.data'), t('nav.versions')]}
      title={t('workflow.title')}
      subtitle={t('workflow.subtitle')}
    />
  );
  if (overview.isError || settings.isError || structure.isError) {
    return (
      <div className="mx-auto flex max-w-[1280px] flex-col gap-6">
        {header}
        <ErrorState
          onRetry={() => {
            void overview.refetch();
            void settings.refetch();
            void structure.refetch();
          }}
        />
      </div>
    );
  }
  if (!overview.data || !settings.data || !structure.data) {
    return (
      <div className="mx-auto flex max-w-[1280px] flex-col gap-6" data-testid="page-skeleton">
        {header}
        <div className="grid gap-3 sm:grid-cols-2 lg:grid-cols-4">
          {Array.from({ length: 4 }, (_, i) => (
            <Skeleton key={i} className="h-24 w-full" />
          ))}
        </div>
        <Skeleton className="h-64 w-full" />
      </div>
    );
  }
  return (
    <VersionsView states={overview.data} view={settings.data} structure={structure.data} header={header} />
  );
}
