/** Per-user interface preferences, kept on this computer only. */
type PreferenceKey = 'theme' | 'language' | 'density' | 'sidebar' | 'accent' | 'style';

const PREFIX = 'consolida.';

export function readPreference(key: PreferenceKey): string | null {
  try {
    return globalThis.localStorage?.getItem(PREFIX + key) ?? null;
  } catch {
    return null;
  }
}

export function writePreference(key: PreferenceKey, value: string): void {
  try {
    globalThis.localStorage?.setItem(PREFIX + key, value);
  } catch {
    // Storage unavailable (private mode): the preference lasts for the session.
  }
}
