import { useMemo, useState } from 'react';
import type { SettingsView } from '@/backend/generated/SettingsView';
import type { StructureView } from '@/backend/generated/StructureView';
import { EmptyState } from '@/components/ui/empty-state';
import { ErrorState } from '@/components/ui/error-state';
import { PageHeader } from '@/components/ui/page-header';
import { SegmentedControl } from '@/components/ui/segmented-control';
import { Skeleton } from '@/components/ui/skeleton';
import { useSettings } from '@/features/settings/use-settings';
import { useCodeT } from '@/lib/i18n-helpers';
import { useStructure } from '@/project/use-project';
import { useFilters } from '@/stores/filters';
import { AllocationTab } from './allocation-tab';
import { ConsolidationControls, defaultChoices, toRequest, type Choices } from './controls';
import { CoveragePanel } from './coverage-panel';
import { DrillSheet } from './drill-sheet';
import { PnlTab, type CellRef } from './pnl-tab';
import { ReciprocityTab } from './reciprocity-tab';
import { useConsolidation, useLabels } from './use-consolidation';

type Tab = 'pnl' | 'reciprocity' | 'allocation';

function TableSkeleton() {
  return (
    <div className="flex flex-col gap-1.5" data-testid="conso-loading">
      {Array.from({ length: 10 }, (_, i) => (
        <Skeleton key={i} className="h-9 w-full" />
      ))}
    </div>
  );
}

interface ViewProps {
  view: SettingsView;
  structure: StructureView;
  initial: Choices;
}

/**
 * Default months: the fiscal year, up to the last month with actuals so
 * that actuals and budgets are compared over the same months (EX-D00).
 */
function useInitialChoices(view: SettingsView | undefined, structure: StructureView | undefined) {
  const base = useMemo(() => (view && structure ? defaultChoices(view, structure) : null), [view, structure]);
  const actual = base?.versions.find(
    (c) => view?.settings.versions.find((v) => v.code === c)?.kind === 'REALISE',
  );
  const probe = useConsolidation(
    base && actual
      ? toRequest({ ...base, versions: [actual] }, 'aggregated', false, [{ kind: 'PERIOD' }])
      : null,
  );
  if (!base) return null;
  if (!actual) return base;
  if (probe.isError) return base;
  if (!probe.data) return null;
  const last = probe.data.cells
    .filter((c) => c.values.some((v) => v !== 0))
    .map((c) => c.key[0] ?? '')
    .sort()
    .pop();
  return last && last >= base.from && last < base.to ? { ...base, to: last } : base;
}

function ConsolidationView({ view, structure, initial }: ViewProps) {
  const { t } = useCodeT();
  const { mode, unit, allocation } = useFilters();
  const labels = useLabels(view, structure);
  const [choices, setChoices] = useState<Choices>(initial);
  const [tab, setTab] = useState<Tab>('pnl');
  const [cell, setCell] = useState<CellRef | null>(null);

  const familyQuery = useMemo(
    () => toRequest(choices, mode, allocation, [{ kind: 'FAMILY' }]),
    [choices, mode, allocation],
  );
  const accountQuery = useMemo(
    () => toRequest(choices, mode, allocation, [{ kind: 'FAMILY' }, { kind: 'ACCOUNT' }]),
    [choices, mode, allocation],
  );
  const families = useConsolidation(familyQuery);
  const accounts = useConsolidation(accountQuery);
  const failed = families.isError || accounts.isError;
  const ready = families.data && accounts.data && familyQuery && accountQuery;

  return (
    <div className="mx-auto flex max-w-[1280px] flex-col gap-6">
      <PageHeader
        breadcrumb={[t('nav.groups.steering'), t('nav.consolidation')]}
        title={t('consolidation.title')}
        subtitle={t('consolidation.subtitle', { unit: t(`units.${unit}`) })}
      />
      <ConsolidationControls view={view} structure={structure} value={choices} onChange={setChoices} />
      {view.settings.versions.length === 0 ? (
        <EmptyState title={t('consolidation.noVersionTitle')} body={t('consolidation.noVersionBody')} />
      ) : !familyQuery ? (
        <EmptyState title={t('consolidation.incompleteTitle')} body={t('consolidation.incompleteBody')} />
      ) : failed ? (
        <ErrorState
          onRetry={() => {
            void families.refetch();
            void accounts.refetch();
          }}
        />
      ) : !ready ? (
        <TableSkeleton />
      ) : (
        <>
          <CoveragePanel cube={families.data} labels={labels} unit={unit} />
          <div className="-mx-1 max-w-full overflow-x-auto px-1 pb-1">
            <SegmentedControl<Tab>
              label={t('consolidation.tabs.label')}
              value={tab}
              onChange={setTab}
              testId="conso-tabs"
              options={[
                { value: 'pnl', label: t('consolidation.tabs.pnl') },
                { value: 'reciprocity', label: t('consolidation.tabs.reciprocity') },
                { value: 'allocation', label: t('consolidation.tabs.allocation') },
              ]}
            />
          </div>
          {tab === 'pnl' ? (
            families.data.cells.length === 0 ? (
              <EmptyState title={t('consolidation.emptyTitle')} body={t('consolidation.emptyBody')} />
            ) : (
              <PnlTab
                view={view}
                labels={labels}
                unit={unit}
                families={{ query: familyQuery, cube: families.data }}
                accounts={{ query: accountQuery, cube: accounts.data }}
                onDrill={setCell}
              />
            )
          ) : tab === 'reciprocity' ? (
            <ReciprocityTab
              rows={families.data.reciprocity}
              labels={labels}
              unit={unit}
              consolidated={mode === 'consolidated'}
            />
          ) : (
            <AllocationTab
              steps={families.data.allocations}
              labels={labels}
              unit={unit}
              enabled={allocation}
            />
          )}
          <p className="text-caption text-text-3">{t('consolidation.clickHint')}</p>
        </>
      )}
      <DrillSheet cell={cell} labels={labels} unit={unit} onClose={() => setCell(null)} />
    </div>
  );
}

/** Consolidation engine screen (PRD §6, phase 3): result, reciprocity, allocations. */
export function ConsolidationPage() {
  const settings = useSettings();
  const structure = useStructure();
  const initial = useInitialChoices(settings.data, structure.data);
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
  if (!settings.data || !structure.data || !initial) {
    return (
      <div className="mx-auto max-w-[1280px]" data-testid="page-skeleton">
        <Skeleton className="h-9 w-96 max-w-full" />
        <Skeleton className="mt-8 h-32 w-full" />
        <div className="mt-6">
          <TableSkeleton />
        </div>
      </div>
    );
  }
  return <ConsolidationView view={settings.data} structure={structure.data} initial={initial} />;
}
