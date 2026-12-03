import type { ReactNode } from 'react';
import { useTranslation } from 'react-i18next';
import { Toaster } from '@/components/ui/toast';
import { SetupWizard } from '@/features/setup/setup-wizard';
import { CommandPalette } from '../command-palette';
import { FilterBar } from './filter-bar';
import { MobileTabbar } from './mobile-tabbar';
import { Sidebar } from './sidebar';
import { useFilterUrl } from './use-filter-url';

export function AppShell({ children }: { children: ReactNode }) {
  const { t } = useTranslation();
  useFilterUrl();
  return (
    <div className="flex min-h-dvh bg-bg text-text">
      <a
        href="#main"
        className="sr-only z-50 rounded-sm bg-accent px-3 py-2 text-accent-contrast focus:not-sr-only focus:fixed focus:start-4 focus:top-4"
      >
        {t('app.skip')}
      </a>
      <Sidebar />
      <div className="flex min-w-0 flex-1 flex-col">
        <FilterBar />
        <main
          id="main"
          tabIndex={-1}
          className="flex-1 px-4 pt-6 pb-24 outline-none md:px-8 md:pt-8 md:pb-12"
        >
          {children}
        </main>
      </div>
      <MobileTabbar />
      <CommandPalette />
      <SetupWizard />
      <Toaster />
    </div>
  );
}
