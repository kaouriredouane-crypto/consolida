import { Monitor, Moon, ShieldCheck, Sun } from 'lucide-react';
import type { ReactNode } from 'react';
import { useTranslation } from 'react-i18next';
import { BrandMark } from '@/components/layout/brand-mark';
import { SegmentedControl } from '@/components/ui/segmented-control';
import type { Language } from '@/i18n';
import { cn } from '@/lib/cn';
import type { ThemeMode } from '@/lib/theme';
import { usePreferences } from '@/stores/preferences';

/** Full-screen layout of the access screens (welcome, login, creation). */
export function AuthLayout({ children, wide = false }: { children: ReactNode; wide?: boolean }) {
  const { t } = useTranslation();
  const { themeMode, setThemeMode, language, setLanguage } = usePreferences();
  return (
    <div className="flex min-h-dvh flex-col bg-bg text-text">
      <header className="flex items-center justify-between gap-3 px-4 py-4 md:px-8">
        <div className="flex items-center gap-3">
          <BrandMark className="size-8" />
          <span className="text-h3 font-semibold">{t('app.name')}</span>
        </div>
        <div className="flex items-center gap-2">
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
        </div>
      </header>
      <main
        id="main"
        className="flex flex-1 items-start justify-center px-4 pt-4 pb-12 md:items-center md:pt-0"
      >
        <div className={cn('w-full', wide ? 'max-w-4xl' : 'max-w-md')}>{children}</div>
      </main>
      <footer className="flex items-center justify-center gap-2 px-4 pb-6 text-caption text-text-3">
        <ShieldCheck className="size-3.5" aria-hidden="true" />
        {t('welcome.local')}
      </footer>
    </div>
  );
}
