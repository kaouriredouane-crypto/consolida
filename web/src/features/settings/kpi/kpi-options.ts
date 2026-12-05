import type { SectorKpiUnit } from '@/backend/generated/SectorKpiUnit';
import { resources } from '@/i18n';
import { useCodeT } from '@/lib/i18n-helpers';
import type { Option } from '../record-fields';
import type { SettingsData } from '../settings-data';

/** Units of a per-unit amount (core `PER_UNIT_CODES`). */
export const PER_UNIT_CODES = [
  'FTE',
  'ACT',
  'HOUR',
  'DAY',
  'PATIENT_DAY',
  'BED',
  'STORE',
  'SQM',
  'TICKET',
  'UNIT',
  'STUDENT',
] as const;
/** Units of a quantity (core `QUANTITY_CODES`). */
export const QUANTITY_CODES = ['HOURS', 'DAYS', 'MONTHS', 'COUNT', 'RATIO'] as const;
export const KPI_UNITS: SectorKpiUnit[] = ['PERCENT', 'MONEY', 'MONEY_PER_UNIT', 'QUANTITY'];
export const KPI_DIRECTIONS = ['UP', 'DOWN', 'TARGET'] as const;

/** Per-unit codes allowed for a unit (none for a percentage or an amount). */
export function perCodes(unit: SectorKpiUnit): readonly string[] {
  if (unit === 'MONEY_PER_UNIT') return PER_UNIT_CODES;
  if (unit === 'QUANTITY') return QUANTITY_CODES;
  return [];
}

/** Every KPI that can carry a target: the library, then the custom KPIs. */
export function useKpiOptions({ view }: SettingsData): Option[] {
  const { t, tc, i18n } = useCodeT();
  const en = i18n.language === 'en';
  const custom = view.settings.customKpis.map((k) => ({
    value: k.code,
    label: `${en ? k.labelEn : k.labelFr} · ${t('settings.customKpis.customTag')}`,
  }));
  const lib = Object.keys(resources.fr.translation.kpiLibrary)
    .map((code) => ({ value: code, label: tc(`kpiLibrary.${code}.label`) }))
    .sort((a, b) => a.label.localeCompare(b.label, i18n.language));
  return [...custom, ...lib];
}

/** Label of a KPI in the settings tables. */
export function useKpiName({ view }: SettingsData): (code: string) => string {
  const { tc, i18n } = useCodeT();
  const en = i18n.language === 'en';
  return (code) => {
    const k = view.settings.customKpis.find((x) => x.code === code);
    if (k) return en ? k.labelEn : k.labelFr;
    return tc(`kpiLibrary.${code}.label`, { defaultValue: code });
  };
}
