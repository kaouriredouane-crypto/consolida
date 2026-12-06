import { create } from 'zustand';
import i18n, { applyDocumentLanguage, isLanguage, type Language } from '@/i18n';
import { readPreference, writePreference } from '@/lib/preferences';
import {
  applyTheme,
  applyVisualStyle,
  resolveTheme,
  storedThemeMode,
  storedVisualStyle,
  systemPrefersDark,
  type ThemeMode,
  type VisualStyle,
} from '@/lib/theme';

export type Density = 'comfortable' | 'compact';

interface PreferencesState {
  themeMode: ThemeMode;
  visualStyle: VisualStyle;
  language: Language;
  density: Density;
  sidebarCollapsed: boolean;
  setThemeMode: (mode: ThemeMode) => void;
  setVisualStyle: (style: VisualStyle) => void;
  setLanguage: (language: Language) => void;
  setDensity: (density: Density) => void;
  setSidebarCollapsed: (collapsed: boolean) => void;
}

const storedDensity: Density = readPreference('density') === 'compact' ? 'compact' : 'comfortable';

export function applyDensity(density: Density): void {
  document.documentElement.dataset.density = density;
}

export const usePreferences = create<PreferencesState>((set) => ({
  themeMode: storedThemeMode(),
  visualStyle: storedVisualStyle(),
  language: isLanguage(i18n.language) ? i18n.language : 'fr',
  density: storedDensity,
  sidebarCollapsed: readPreference('sidebar') === 'collapsed',
  setDensity: (density) => {
    writePreference('density', density);
    applyDensity(density);
    set({ density });
  },
  setSidebarCollapsed: (sidebarCollapsed) => {
    writePreference('sidebar', sidebarCollapsed ? 'collapsed' : 'expanded');
    set({ sidebarCollapsed });
  },
  setThemeMode: (themeMode) => {
    writePreference('theme', themeMode);
    applyTheme(resolveTheme(themeMode, systemPrefersDark()));
    set({ themeMode });
  },
  setVisualStyle: (visualStyle) => {
    writePreference('style', visualStyle);
    applyVisualStyle(visualStyle);
    set({ visualStyle });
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
