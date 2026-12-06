import { readPreference } from './preferences';

export const THEME_MODES = ['light', 'dark', 'system'] as const;
export type ThemeMode = (typeof THEME_MODES)[number];
export type ResolvedTheme = 'light' | 'dark';

export function isThemeMode(value: unknown): value is ThemeMode {
  return typeof value === 'string' && (THEME_MODES as readonly string[]).includes(value);
}

export function storedThemeMode(): ThemeMode {
  const stored = readPreference('theme');
  return isThemeMode(stored) ? stored : 'system';
}

export function resolveTheme(mode: ThemeMode, prefersDark: boolean): ResolvedTheme {
  if (mode === 'system') return prefersDark ? 'dark' : 'light';
  return mode;
}

export function systemPrefersDark(): boolean {
  return globalThis.matchMedia?.('(prefers-color-scheme: dark)').matches ?? false;
}

/** Visual styles the user can pick (DESIGN §2.6); « Éditorial » is the default. */
export const VISUAL_STYLES = ['editorial', 'instrument', 'swiss'] as const;
export type VisualStyle = (typeof VISUAL_STYLES)[number];

export function storedVisualStyle(): VisualStyle {
  const stored = readPreference('style');
  return (VISUAL_STYLES as readonly string[]).includes(stored ?? '') ? (stored as VisualStyle) : 'editorial';
}

export function nextVisualStyle(style: VisualStyle): VisualStyle {
  return VISUAL_STYLES[(VISUAL_STYLES.indexOf(style) + 1) % VISUAL_STYLES.length] ?? 'editorial';
}

export function applyVisualStyle(style: VisualStyle): void {
  document.documentElement.dataset.style = style;
}

export function applyTheme(theme: ResolvedTheme): void {
  document.documentElement.dataset.theme = theme;
}
