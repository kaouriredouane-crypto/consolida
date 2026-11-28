import { create } from 'zustand';
import i18n, { applyDocumentLanguage, isLanguage, type Language } from '@/i18n';
import { writePreference } from '@/lib/preferences';
import { applyTheme, resolveTheme, storedThemeMode, systemPrefersDark, type ThemeMode } from '@/lib/theme';

interface PreferencesState {
  themeMode: ThemeMode;
  language: Language;
  setThemeMode: (mode: ThemeMode) => void;
  setLanguage: (language: Language) => void;
}

export const usePreferences = create<PreferencesState>((set) => ({
  themeMode: storedThemeMode(),
  language: isLanguage(i18n.language) ? i18n.language : 'fr',
  setThemeMode: (themeMode) => {
    writePreference('theme', themeMode);
    applyTheme(resolveTheme(themeMode, systemPrefersDark()));
    set({ themeMode });
  },
  setLanguage: (language) => {
    writePreference('language', language);
    void i18n.changeLanguage(language);
    applyDocumentLanguage(language);
    set({ language });
  },
}));

/** Follows OS theme changes while the "system" mode is selected. */
export function watchSystemTheme(): () => void {
  const media = globalThis.matchMedia?.('(prefers-color-scheme: dark)');
  if (!media) return () => undefined;
  const listener = (event: MediaQueryListEvent) => {
    if (usePreferences.getState().themeMode === 'system') {
      applyTheme(event.matches ? 'dark' : 'light');
    }
  };
  media.addEventListener('change', listener);
  return () => media.removeEventListener('change', listener);
}
