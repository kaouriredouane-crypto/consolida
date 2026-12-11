import { useRouterState } from '@tanstack/react-router';
import { CalendarRange, GitCompareArrows, RotateCcw, SlidersHorizontal, Users } from 'lucide-react';
import { forwardRef, useState, type ComponentPropsWithoutRef, type ReactNode } from 'react';
import { Button } from '@/components/ui/button';
import { Popover } from '@/components/ui/popover';
import { SegmentedControl } from '@/components/ui/segmented-control';
import { SidePanel } from '@/components/ui/side-panel';
import { useSettings } from '@/features/settings/use-settings';
import type { Unit } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { useStructure } from '@/project/use-project';
import { useFilters, type ConsolidationMode } from '@/stores/filters';
import { PerimeterField, PeriodFields, VersionFields, useFilterTexts } from './filter-fields';
import { useResolvedFilters } from './use-dashboard';

/** Pages driven by the common period, versions and perimeter. */
export const DASHBOARD_PATHS = [
  '/',
  '/pnl',
  '/bridge',
  '/heatmap',
  '/trends',
  '/axes',
  '/controls',
  '/analysis',
];

export function useOnDashboard(): boolean {
  const path = useRouterState({ select: (s) => s.location.pathname });
  return DASHBOARD_PATHS.includes(path);
}

interface ChipProps extends ComponentPropsWithoutRef<'button'> {
  icon: ReactNode;
  label: string;
  value: string;
}

const Chip = forwardRef<HTMLButtonElement, ChipProps>(function Chip(
  { icon, label, value, className, ...rest },
  ref,
) {
  return (
    <button
      ref={ref}
      type="button"
      title={`${label} : ${value}`}
      className={`inline-flex h-8 max-w-[16rem] min-w-0 items-center gap-2 rounded-sm border border-border bg-surface px-2.5 text-small whitespace-nowrap text-text hover:bg-surface-2 focus-visible:outline-2 focus-visible:outline-accent data-[state=open]:border-accent [&_svg]:size-3.5 [&_svg]:shrink-0 [&_svg]:text-text-3 ${className ?? ''}`}
      {...rest}
    >
      {icon}
      <span className="sr-only">{label} :</span>
      <span className="truncate font-medium">{value}</span>
    </button>
  );
});

function useFilterData() {
  const settings = useSettings();
  const structure = useStructure();
  const view = settings.data;
  const tree = structure.data;
  const resolved = useResolvedFilters(view, tree);
  return view && tree && resolved ? { view, structure: tree, resolved } : null;
}

/** Period, versions and perimeter chips of the filter bar (EX-D00). */
export function DashboardChips() {
  const { t } = useCodeT();
  const data = useFilterData();
  if (!data || data.view.settings.versions.length === 0) return null;
  return <Chips {...data} label={t('filters.label')} />;
}

function Chips({
  view,
  structure,
  resolved,
}: NonNullable<ReturnType<typeof useFilterData>> & { label: string }) {
  const { t } = useCodeT();
  const texts = useFilterTexts(view, structure, resolved);
  return (
    <div className="flex min-w-0 items-center gap-2" data-testid="dashboard-chips">
      <Popover
        label={t('filters.period')}
        trigger={
          <Chip
            icon={<CalendarRange aria-hidden="true" />}
            label={t('filters.period')}
            value={texts.period}
            className="shrink-0"
            data-testid="chip-period"
          />
        }
      >
        <PeriodFields value={resolved} />
      </Popover>
      <Popover
        label={t('filters.versions')}
        trigger={
          <Chip
            icon={<GitCompareArrows aria-hidden="true" />}
            label={t('filters.versions')}
            value={texts.versions}
            className="hidden shrink-0 lg:inline-flex"
            data-testid="chip-versions"
          />
        }
      >
        <VersionFields view={view} value={resolved} />
      </Popover>
      <Popover
        label={t('filters.scope')}
        trigger={
          <Chip
            icon={<Users aria-hidden="true" />}
            label={t('filters.scope')}
            value={texts.perimeter}
            className="hidden xl:inline-flex"
            data-testid="chip-perimeter"
          />
        }
      >
        <PerimeterField view={view} structure={structure} value={resolved} />
      </Popover>
    </div>
  );
}

/** Every filter in one panel: mobile, and the chips hidden on narrow screens. */
export function FilterPanelButton({ className }: { className?: string }) {
  const { t } = useCodeT();
  const [open, setOpen] = useState(false);
  const data = useFilterData();
  const { mode, setMode, unit, setUnit, allocation, setAllocation, resetDashboard } = useFilters();
  const onDashboard = useOnDashboard();
  if (!onDashboard || !data || data.view.settings.versions.length === 0) return null;
  return (
    <>
      <button
        type="button"
        onClick={() => setOpen(true)}
        aria-label={t('filters.all')}
        title={t('filters.all')}
        data-testid="filters-open"
        className={`grid size-8 shrink-0 place-items-center rounded-sm border border-border text-text-2 hover:bg-surface-2 hover:text-text ${className ?? ''}`}
      >
        <SlidersHorizontal className="size-4" aria-hidden="true" />
      </button>
      <SidePanel open={open} onOpenChange={setOpen} title={t('filters.all')}>
        <div className="flex flex-col gap-6" data-testid="filters-panel">
          <PeriodFields value={data.resolved} />
          <VersionFields view={data.view} value={data.resolved} />
          <PerimeterField view={data.view} structure={data.structure} value={data.resolved} />
          <div className="flex flex-col gap-2">
            <span className="text-small font-medium text-text">{t('filters.mode')}</span>
            <SegmentedControl<ConsolidationMode>
              label={t('filters.mode')}
              value={mode}
              onChange={setMode}
              options={[
                { value: 'aggregated', label: t('filters.aggregated') },
                { value: 'consolidated', label: t('filters.consolidated') },
              ]}
            />
          </div>
          <div className="flex flex-col gap-2">
            <span className="text-small font-medium text-text">{t('filters.allocation')}</span>
            <SegmentedControl<'before' | 'after'>
              label={t('filters.allocation')}
              value={allocation ? 'after' : 'before'}
              onChange={(v) => setAllocation(v === 'after')}
              options={[
                { value: 'before', label: t('filters.before') },
                { value: 'after', label: t('filters.after') },
              ]}
            />
          </div>
          <div className="flex flex-col gap-2">
            <span className="text-small font-medium text-text">{t('filters.unit')}</span>
            <SegmentedControl<Unit>
              label={t('filters.unit')}
              value={unit}
              onChange={setUnit}
              options={[
                { value: 'MAD', label: t('units.MAD') },
                { value: 'kMAD', label: t('units.kMAD') },
                { value: 'MMAD', label: t('units.MMAD') },
              ]}
            />
          </div>
          <Button variant="secondary" onClick={resetDashboard} data-testid="filters-reset">
            <RotateCcw aria-hidden="true" />
            {t('filters.reset')}
          </Button>
        </div>
      </SidePanel>
    </>
  );
}
