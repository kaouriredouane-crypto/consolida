import * as Dialog from '@radix-ui/react-dialog';
import { useNavigate } from '@tanstack/react-router';
import { Command } from 'cmdk';
import {
  ArrowRightLeft,
  Building2,
  FileSpreadsheet,
  GitCompareArrows,
  Hash,
  Languages,
  ListTree,
  Palette,
  Rows3,
  SunMoon,
  Table2,
} from 'lucide-react';
import { useEffect, type ReactNode } from 'react';
import { create } from 'zustand';
import { NAV } from '@/app/nav';
import { useSavedViews } from '@/features/dashboard/use-analytics';
import { useSettings } from '@/features/settings/use-settings';
import { useProjectStatus, useStructure } from '@/project/use-project';
import { useCodeT } from '@/lib/i18n-helpers';
import { nextVisualStyle } from '@/lib/theme';
import { useFilters } from '@/stores/filters';
import { usePreferences } from '@/stores/preferences';

export const usePalette = create<{ open: boolean; setOpen: (open: boolean) => void }>((set) => ({
  open: false,
  setOpen: (open) => set({ open }),
}));

function Item({
  children,
  onSelect,
  icon,
  hint,
}: {
  children: ReactNode;
  onSelect: () => void;
  icon: ReactNode;
  hint?: string;
}) {
  return (
    <Command.Item
      onSelect={onSelect}
      className="flex h-10 cursor-pointer items-center gap-3 rounded-sm px-3 text-body text-text data-[selected=true]:bg-accent-soft data-[selected=true]:text-accent [&_svg]:size-4 [&_svg]:shrink-0 [&_svg]:text-text-3"
    >
      {icon}
      <span className="flex-1 truncate">{children}</span>
      {hint ? <span className="text-caption text-text-3">{hint}</span> : null}
    </Command.Item>
  );
}

const groupClass =
  'px-1 py-1 [&_[cmdk-group-heading]]:caption-label [&_[cmdk-group-heading]]:px-3 [&_[cmdk-group-heading]]:py-2 [&_[cmdk-group-heading]]:text-text-3';

/** Command palette, Ctrl+K / Cmd+K everywhere (EX-U01). */
export function CommandPalette() {
  const { t } = useCodeT();
  const { open, setOpen } = usePalette();
  const navigate = useNavigate();
  const prefs = usePreferences();
  const filters = useFilters();
  const grants = useProjectStatus().data?.session?.grants ?? [];
  const allowed = (p?: string) => !p || grants.some((g) => g.permission === p && g.access !== 'DENIED');

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k') {
        e.preventDefault();
        setOpen(!usePalette.getState().open);
      }
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [setOpen]);

  const run = (action: () => void) => {
    setOpen(false);
    action();
  };
  const dark = document.documentElement.dataset.theme === 'dark';

  return (
    <Dialog.Root open={open} onOpenChange={setOpen}>
      <Dialog.Portal>
        <Dialog.Overlay className="fixed inset-0 z-50 bg-overlay" />
        <Dialog.Content className="fixed start-1/2 top-[12vh] z-50 w-[calc(100%-2rem)] max-w-xl -translate-x-1/2 overflow-hidden rounded-lg border border-border bg-surface shadow-float outline-none rtl:translate-x-1/2">
          <Dialog.Title className="sr-only">{t('palette.title')}</Dialog.Title>
          <Dialog.Description className="sr-only">{t('palette.hint')}</Dialog.Description>
          <Command label={t('palette.title')} loop>
            <Command.Input
              autoFocus
              placeholder={t('palette.placeholder')}
              className="h-12 w-full border-b border-border bg-transparent px-4 text-body text-text outline-none placeholder:text-text-3"
            />
            <Command.List className="max-h-[min(420px,60vh)] overflow-y-auto p-1">
              <Command.Empty className="px-4 py-8 text-center text-small text-text-3">
                {t('palette.empty')}
              </Command.Empty>
              <Command.Group heading={t('palette.pages')} className={groupClass}>
                {NAV.flatMap((g) => g.items)
                  .filter((i) => i.to && allowed(i.requires))
                  .map(({ key, to, icon: Icon }) => (
                    <Item
                      key={key}
                      icon={<Icon />}
                      onSelect={() => run(() => void navigate({ to: to ?? '/' }))}
                    >
                      {t(`nav.${key}`)}
                    </Item>
                  ))}
              </Command.Group>
              <Command.Group heading={t('palette.actions')} className={groupClass}>
                <Item
                  icon={<SunMoon />}
                  onSelect={() => run(() => prefs.setThemeMode(dark ? 'light' : 'dark'))}
                >
                  {t('palette.toggleTheme')}
                </Item>
                <Item
                  icon={<Languages />}
                  onSelect={() => run(() => prefs.setLanguage(prefs.language === 'fr' ? 'en' : 'fr'))}
                >
                  {t('palette.switchLanguage')}
                </Item>
                <Item
                  icon={<ArrowRightLeft />}
                  onSelect={() =>
                    run(() =>
                      filters.setMode(filters.mode === 'consolidated' ? 'aggregated' : 'consolidated'),
                    )
                  }
                >
                  {t('palette.toggleMode')}
                </Item>
                <Item
                  icon={<Rows3 />}
                  onSelect={() =>
                    run(() => prefs.setDensity(prefs.density === 'compact' ? 'comfortable' : 'compact'))
                  }
                >
                  {t('palette.toggleDensity')}
                </Item>
                <Item
                  icon={<Palette />}
                  onSelect={() => run(() => prefs.setVisualStyle(nextVisualStyle(prefs.visualStyle)))}
                >
                  {t('palette.cycleStyle')}
                </Item>
                <Item icon={<FileSpreadsheet />} onSelect={() => run(() => void navigate({ to: '/import' }))}>
                  {t('palette.startImport')}
                </Item>
              </Command.Group>
              {open ? <ProjectItems run={run} canView={allowed('VIEW_DASHBOARDS')} /> : null}
            </Command.List>
            <p className="border-t border-border px-4 py-2 text-caption text-text-3">{t('palette.hint')}</p>
          </Command>
        </Dialog.Content>
      </Dialog.Portal>
    </Dialog.Root>
  );
}

/**
 * Entities, BUs, accounts, versions and saved views of the open project
 * (loaded only while the palette is open).
 */
function ProjectItems({ run, canView }: { run: (action: () => void) => void; canView: boolean }) {
  const { t, i18n } = useCodeT();
  const navigate = useNavigate();
  const structure = useStructure().data;
  const settings = useSettings().data?.settings;
  const views = useSavedViews().data ?? [];
  const filters = useFilters();
  const en = i18n.language === 'en';
  if (!structure || !settings) return null;
  const focus = (entity: string, to: '/' | '/pnl') =>
    run(() => {
      filters.setDashboard({ perimeter: `E:${entity}` });
      void navigate({ to });
    });
  const versions = settings.versions.filter((v) => v.code !== filters.dashboard.reference);
  return (
    <>
      <Command.Group heading={t('palette.entities')} className={groupClass}>
        {structure.entities.flatMap(({ entity: e, bus }) => [
          <Item key={e.code} icon={<Building2 />} hint={e.code} onSelect={() => focus(e.code, '/')}>
            {e.name}
          </Item>,
          ...bus.map((b) => (
            <Item key={b.code} icon={<Hash />} hint={e.code} onSelect={() => focus(e.code, '/pnl')}>
              {b.name}
            </Item>
          )),
        ])}
      </Command.Group>
      {canView ? (
        <Command.Group heading={t('palette.accounts')} className={groupClass}>
          {settings.accounts.map((a) => (
            <Item
              key={a.code}
              icon={<ListTree />}
              hint={a.code}
              onSelect={() =>
                run(
                  () =>
                    void navigate({
                      to: '/lines',
                      search: ((s: Record<string, unknown>) => ({ ...s, l: `A:${a.code}` })) as never,
                    }),
                )
              }
            >
              {en ? a.labelEn : a.labelFr}
            </Item>
          ))}
        </Command.Group>
      ) : null}
      {canView && versions.length > 0 ? (
        <Command.Group heading={t('palette.versions')} className={groupClass}>
          {versions.map((v) => (
            <Item
              key={v.code}
              icon={<GitCompareArrows />}
              hint={v.code}
              onSelect={() => run(() => filters.setDashboard({ compare: v.code }))}
            >
              {t('palette.compareTo', { version: v.label })}
            </Item>
          ))}
        </Command.Group>
      ) : null}
      {canView && views.length > 0 ? (
        <Command.Group heading={t('palette.views')} className={groupClass}>
          {views.map((v) => (
            <Item
              key={v.id}
              icon={<Table2 />}
              hint={v.authorName}
              onSelect={() => run(() => void navigate({ to: '/views', search: { v: v.id } as never }))}
            >
              {v.name}
            </Item>
          ))}
        </Command.Group>
      ) : null}
    </>
  );
}
