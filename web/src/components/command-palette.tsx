import * as Dialog from '@radix-ui/react-dialog';
import { useNavigate } from '@tanstack/react-router';
import { Command } from 'cmdk';
import { ArrowRightLeft, Building2, FileSpreadsheet, Hash, Languages, Rows3, SunMoon } from 'lucide-react';
import { useEffect, type ReactNode } from 'react';
import { create } from 'zustand';
import { NAV } from '@/app/nav';
import { useDemo } from '@/demo/use-demo';
import { useProjectStatus } from '@/project/use-project';
import { useCodeT } from '@/lib/i18n-helpers';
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
  const { t, tc } = useCodeT();
  const { open, setOpen } = usePalette();
  const navigate = useNavigate();
  const demo = useDemo();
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
                <Item icon={<FileSpreadsheet />} onSelect={() => run(() => void navigate({ to: '/import' }))}>
                  {t('palette.startImport')}
                </Item>
              </Command.Group>
              {demo.data ? (
                <>
                  <Command.Group heading={t('palette.entities')} className={groupClass}>
                    {demo.data.structure.entities.flatMap((e) => [
                      <Item
                        key={e.code}
                        icon={<Building2 />}
                        hint={e.code}
                        onSelect={() => run(() => void navigate({ to: '/structure' }))}
                      >
                        {e.name}
                      </Item>,
                      ...e.bus.map((b) => (
                        <Item
                          key={b.code}
                          icon={<Hash />}
                          hint={e.shortName}
                          onSelect={() => run(() => void navigate({ to: '/structure' }))}
                        >
                          {b.name}
                        </Item>
                      )),
                    ])}
                  </Command.Group>
                  <Command.Group heading={t('palette.accounts')} className={groupClass}>
                    {demo.data.pnl.drills.map((d) => (
                      <Item
                        key={d.accountCode}
                        icon={<Hash />}
                        hint={d.accountCode}
                        onSelect={() => run(() => void navigate({ to: '/pnl' }))}
                      >
                        {tc(`accounts.${d.accountCode}`)}
                      </Item>
                    ))}
                  </Command.Group>
                </>
              ) : null}
            </Command.List>
            <p className="border-t border-border px-4 py-2 text-caption text-text-3">{t('palette.hint')}</p>
          </Command>
        </Dialog.Content>
      </Dialog.Portal>
    </Dialog.Root>
  );
}
