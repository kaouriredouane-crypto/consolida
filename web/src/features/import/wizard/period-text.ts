import type { PeriodLabel } from '@/backend/generated/PeriodLabel';
import { useCodeT } from '@/lib/i18n-helpers';

/** Readable period label: « janvier », « janvier 2027 », « T2 », « S1 », « Année ». */
export function usePeriodText() {
  const { t, locale } = useCodeT();
  return (p: PeriodLabel | null): string => {
    if (!p) return '—';
    switch (p.kind) {
      case 'month': {
        const name = new Intl.DateTimeFormat(locale, { month: 'long', timeZone: 'UTC' }).format(
          new Date(Date.UTC(2000, p.month - 1, 1)),
        );
        return p.year === null ? name : `${name} ${p.year}`;
      }
      case 'quarter':
        return t('import.periods.quarter', { n: String(p.n) });
      case 'half':
        return t('import.periods.half', { n: String(p.n) });
      default:
        return t('import.periods.year');
    }
  };
}
