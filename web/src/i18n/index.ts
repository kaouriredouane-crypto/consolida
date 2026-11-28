import i18n from 'i18next';
import { initReactI18next } from 'react-i18next';
import en from './en.json';
import fr from './fr.json';
import { readPreference } from '@/lib/preferences';

export const LANGUAGES = ['fr', 'en'] as const;
export type Language = (typeof LANGUAGES)[number];

/** Text direction per language; ready for Arabic (rtl) in a later version. */
export const DIRECTION: Record<Language, 'ltr' | 'rtl'> = { fr: 'ltr', en: 'ltr' };

export const resources = { fr: { translation: fr }, en: { translation: en } } as const;

export function isLanguage(value: unknown): value is Language {
  return typeof value === 'string' && (LANGUAGES as readonly string[]).includes(value);
}

const stored = readPreference('language');

void i18n.use(initReactI18next).init({
  resources,
  lng: isLanguage(stored) ? stored : 'fr',
  fallbackLng: 'fr',
  interpolation: { escapeValue: false },
  returnNull: false,
});

export function applyDocumentLanguage(language: Language): void {
  document.documentElement.lang = language;
  document.documentElement.dir = DIRECTION[language];
}

export default i18n;
