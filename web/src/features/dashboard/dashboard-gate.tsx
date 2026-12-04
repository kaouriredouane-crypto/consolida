import { Link } from '@tanstack/react-router';
import { Upload } from 'lucide-react';
import type { ReactNode } from 'react';
import type { DashboardRequest } from '@/backend/generated/DashboardRequest';
import type { SettingsView } from '@/backend/generated/SettingsView';
import type { StructureView } from '@/backend/generated/StructureView';
import { Button } from '@/components/ui/button';
import { EmptyState } from '@/components/ui/empty-state';
import { ErrorState } from '@/components/ui/error-state';
import { useLabels, type Labels } from '@/features/consolidation/use-consolidation';
import { useSettings } from '@/features/settings/use-settings';
import { useCodeT } from '@/lib/i18n-helpers';
import { useStructure } from '@/project/use-project';
import { useDashboardRequest, useResolvedFilters, type ResolvedFilters } from './use-dashboard';

export interface DashboardContext {
  view: SettingsView;
  structure: StructureView;
  labels: Labels;
  resolved: ResolvedFilters;
  request: DashboardRequest;
}

interface Props {
  skeleton: ReactNode;
  /** Page header, kept above the empty and error states. */
  header: ReactNode;
  children: (ctx: DashboardContext) => ReactNode;
}

/** Loads the project and the filters of a dashboard page; empty states. */
export function DashboardGate({ skeleton, header, children }: Props) {
  const { t } = useCodeT();
  const settings = useSettings();
  const structure = useStructure();
  const resolved = useResolvedFilters(settings.data, structure.data);
  const request = useDashboardRequest(resolved);
  if (settings.isError || structure.isError) {
    return (
      <Shell header={header}>
        <ErrorState
          onRetry={() => {
            void settings.refetch();
            void structure.refetch();
          }}
        />
      </Shell>
    );
  }
  if (!settings.data || !structure.data) return <>{skeleton}</>;
  if (settings.data.settings.versions.length < 2 || structure.data.entities.length === 0) {
    return (
      <Shell header={header}>
        <div className="rounded-md border border-border bg-surface shadow-card" data-testid="dashboard-empty">
          <EmptyState
            title={t('dashboard.empty.title')}
            body={t('dashboard.empty.body')}
            action={
              <Button asChild>
                <Link to="/import">
                  <Upload aria-hidden="true" />
                  {t('dashboard.empty.action')}
                </Link>
              </Button>
            }
          />
        </div>
      </Shell>
    );
  }
  if (!resolved) return <>{skeleton}</>;
  if (!request) {
    return (
      <Shell header={header}>
        <div className="rounded-md border border-border bg-surface shadow-card" data-testid="dashboard-same">
          <EmptyState title={t('dashboard.empty.sameTitle')} body={t('dashboard.empty.sameBody')} />
        </div>
      </Shell>
    );
  }
  return (
    <Inner view={settings.data} structure={structure.data} resolved={resolved} request={request}>
      {children}
    </Inner>
  );
}

function Inner({
  view,
  structure,
  resolved,
  request,
  children,
}: Omit<DashboardContext, 'labels'> & { children: Props['children'] }) {
  const labels = useLabels(view, structure);
  return <>{children({ view, structure, labels, resolved, request })}</>;
}

function Shell({ header, children }: { header: ReactNode; children: ReactNode }) {
  return (
    <div className="mx-auto flex max-w-[1280px] flex-col gap-6">
      {header}
      {children}
    </div>
  );
}
