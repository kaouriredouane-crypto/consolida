// Applies the theme before the first paint (no light flash in dark mode).
import { applyTheme, resolveTheme, storedThemeMode, systemPrefersDark } from './lib/theme';

applyTheme(resolveTheme(storedThemeMode(), systemPrefersDark()));
