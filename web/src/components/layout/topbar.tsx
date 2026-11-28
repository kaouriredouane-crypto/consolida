import { Monitor, Moon, Sun } from 'lucide-react';
import { useTranslation } from 'react-i18next';
import { SegmentedControl } from '@/components/ui/segmented-control';
import type { Language } from '@/i18n';
import type { ThemeMode } from '@/lib/theme';
import { usePreferences } from '@/stores/preferences';
import { BrandMark } from './brand-mark';

export function Topbar() {
  const { t } = useTranslation();
  const { themeMode, setThemeMode, language, setLanguage } = usePreferences();

  const themeOptions = [
    { value: 'light', label: t('topbar.themeLight'), icon: <Sun aria-hidden="true" /> },
    { value: 'dark', label: t('topbar.themeDark'), icon: <Moon aria-hidden="true" /> },
    { value: 'system', label: t('topbar.themeSystem'), icon: <Monitor aria-hidden="true" /> },
  ] as const satisfies readonly { value: ThemeMode; label: string; icon: JSX.Element }[];

  const languageOptions = [
    { value: 'fr', label: 'FR' },
    { value: 'en', label: 'EN' },
  ] as const satisfies readonly { value: Language; label: string }[];

  return (
    <header className="flex h-[var(--topbar-height)] shrink-0 items-center gap-3 border-b border-border bg-surface px-4 md:px-8">
      <BrandMark className="size-7 md:hidden" />
      <p className="text-h3 font-semibold md:hidden">{t('app.name')}</p>
      <div className="ms-auto flex items-center gap-2">
        <SegmentedControl
          label={t('topbar.language')}
          value={language}
          options={languageOptions}
          onChange={setLanguage}
          testId="language-switch"
        />
        <SegmentedControl
          label={t('topbar.theme')}
          value={themeMode}
          options={themeOptions}
          onChange={setThemeMode}
          iconOnly
          testId="theme-switch"
        />
      </div>
    </header>
  );
}
