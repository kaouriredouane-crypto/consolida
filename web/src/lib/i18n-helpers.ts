import { useTranslation } from 'react-i18next';

/**
 * Translation of keys built at runtime from codes returned by the core
 * (accounts, families, KPI…). Their existence is checked by a unit test
 * against the demo snapshot.
 */
export function useCodeT() {
  const { t, i18n } = useTranslation();
  const tc = (key: string, values?: Record<string, string>): string =>
    (t as unknown as (k: string, v?: Record<string, string>) => string)(key, values);
  return { t, tc, i18n, locale: i18n.language === 'en' ? 'en-GB' : 'fr-FR' };
}

/** Label of a line code of the income statement (family, account…). */
export function lineLabelKey(kind: string, code: string): string {
  switch (kind) {
    case 'FAMILY':
      return `families.${code}`;
    case 'ACCOUNT':
      return `accounts.${code}`;
    case 'SUBTOTAL':
      return `subtotals.${code}`;
    case 'SYSTEM':
      return `system.${code}`;
    default:
      return code;
  }
}
