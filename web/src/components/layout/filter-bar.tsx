import { Lock, Monitor, Moon, Search, Sun } from 'lucide-react';
import { useTranslation } from 'react-i18next';
import { SegmentedControl } from '@/components/ui/segmented-control';
import type { Language } from '@/i18n';
import type { Unit } from '@/lib/format';
import type { ThemeMode } from '@/lib/theme';
import { useFilters, type ConsolidationMode } from '@/stores/filters';
import { usePreferences } from '@/stores/preferences';
import { usePalette } from '../command-palette';
import { BrandMark } from './brand-mark';
import { SaveIndicator } from './save-indicator';
import { UserMenu } from './user-menu';
import { rpc, useProjectStatus, useStatusMutation } from '@/project/use-project';
import { useSessionMemo } from '@/features/auth/session-memo';
import type { ProjectStatus } from '@/backend';
import { DashboardChips, FilterPanelButton, useOnDashboard } from '@/features/dashboard/filter-chips';

/** Common filter bar, 56 px (DESIGN §3, EX-D00). */
export function FilterBar() {
  const { t } = useTranslation();
  const { mode, setMode, unit, setUnit } = useFilters();
  const { themeMode, setThemeMode, language, setLanguage } = usePreferences();
  const openPalette = usePalette((s) => s.setOpen);
  const login = useProjectStatus().data?.session?.login;
  const setLastLogin = useSessionMemo((s) => s.setLastLogin);
  const lock = useStatusMutation(() => rpc<ProjectStatus>({ cmd: 'lock' }));
  const onDashboard = useOnDashboard();

  return (
    <header
      aria-label={t('filters.label')}
      className="sticky top-0 z-30 flex h-[var(--topbar-height)] shrink-0 items-center gap-2 border-b border-border bg-surface/92 px-4 backdrop-blur md:px-6"
    >
      <div className="flex items-center gap-2 md:hidden">
        <BrandMark className="size-7" />
        <span className="text-h3 font-semibold">{t('app.name')}</span>
      </div>
      <div className="hidden min-w-0 items-center gap-2 md:flex">
        {onDashboard ? <DashboardChips /> : null}
        {/* On the dashboards, mode and unit are also in « All filters »:
            the bar keeps its room for the period, versions and perimeter. */}
        <div className={onDashboard ? 'hidden 2xl:block' : ''}>
          <SegmentedControl<ConsolidationMode>
            label={t('filters.mode')}
            value={mode}
            onChange={setMode}
            testId="mode-switch"
            options={[
              { value: 'aggregated', label: t('filters.aggregated') },
              { value: 'consolidated', label: t('filters.consolidated') },
            ]}
          />
        </div>
        <div className={onDashboard ? 'hidden' : 'hidden xl:block'}>
          <SegmentedControl<Unit>
            label={t('filters.unit')}
            value={unit}
            onChange={setUnit}
            testId="unit-switch"
            options={[
              { value: 'MAD', label: t('units.MAD') },
              { value: 'kMAD', label: t('units.kMAD') },
              { value: 'MMAD', label: t('units.MMAD') },
            ]}
          />
        </div>
      </div>
      <div className="ms-auto flex shrink-0 items-center gap-2 md:ms-2">
        <FilterPanelButton />
        <button
          type="button"
          onClick={() => openPalette(true)}
          aria-keyshortcuts="Control+K"
          className="inline-flex h-8 shrink-0 items-center gap-2 rounded-sm border border-border bg-surface-2 px-2.5 text-small whitespace-nowrap text-text-3 hover:text-text"
        >
          <Search className="size-3.5 shrink-0" aria-hidden="true" />
          <span className="sr-only">{t('filters.search')}</span>
          <kbd className="hidden rounded border border-border px-1 font-sans text-caption lg:inline">
            Ctrl K
          </kbd>
        </button>
      </div>
      <div className="flex items-center gap-2 md:ms-auto">
        <SaveIndicator />
        <div className="hidden sm:block">
          <SegmentedControl<Language>
            label={t('topbar.language')}
            value={language}
            onChange={setLanguage}
            testId="language-switch"
            options={[
              { value: 'fr', label: 'FR' },
              { value: 'en', label: 'EN' },
            ]}
          />
        </div>
        <SegmentedControl<ThemeMode>
          label={t('topbar.theme')}
          value={themeMode}
          onChange={setThemeMode}
          iconOnly
          testId="theme-switch"
          options={[
            { value: 'light', label: t('topbar.themeLight'), icon: <Sun aria-hidden="true" /> },
            { value: 'dark', label: t('topbar.themeDark'), icon: <Moon aria-hidden="true" /> },
            { value: 'system', label: t('topbar.themeSystem'), icon: <Monitor aria-hidden="true" /> },
          ]}
        />
        <UserMenu />
        <button
          type="button"
          aria-label={t('topbar.lock')}
          title={t('topbar.lock')}
          data-testid="topbar-lock"
          onClick={() => {
            if (login) setLastLogin(login);
            lock.mutate(undefined);
          }}
          className="hidden size-8 place-items-center rounded-sm text-text-2 hover:bg-surface-2 hover:text-text lg:grid"
        >
          <Lock className="size-4" aria-hidden="true" />
        </button>
      </div>
    </header>
  );
}
