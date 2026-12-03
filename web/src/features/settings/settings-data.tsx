import type { ReactNode } from 'react';
import type { SettingsView } from '@/backend/generated/SettingsView';
import type { StructureView } from '@/backend/generated/StructureView';
import { ErrorState } from '@/components/ui/error-state';
import { Skeleton } from '@/components/ui/skeleton';
import { useCodeT } from '@/lib/i18n-helpers';
import { useStructure } from '@/project/use-project';
import type { Option } from './record-fields';
import { useSettings } from './use-settings';

export interface SettingsData {
  view: SettingsView;
  structure: StructureView;
  canEdit: boolean;
}

/** Loads settings and structure, with the skeleton and error states. */
export function SettingsFrame({ children }: { children: (data: SettingsData) => ReactNode }) {
  const settings = useSettings();
  const structure = useStructure();
  if (settings.isError || structure.isError) {
    return (
      <ErrorState
        onRetry={() => {
          void settings.refetch();
          void structure.refetch();
        }}
      />
    );
  }
  if (!settings.data || !structure.data) {
    return <Skeleton className="h-[420px] rounded-md" />;
  }
  return <>{children({ view: settings.data, structure: structure.data, canEdit: settings.data.canEdit })}</>;
}

/** Select options built from the project's reference data. */
export function useOptions({ view, structure }: SettingsData) {
  const { tc, i18n } = useCodeT();
  const en = i18n.language === 'en';
  const accounts: Option[] = view.settings.accounts.map((a) => ({
    value: a.code,
    label: `${a.code} · ${en ? a.labelEn : a.labelFr}`,
  }));
  const entities: Option[] = structure.entities.map((n) => ({
    value: n.entity.code,
    label: `${n.entity.code} · ${n.entity.name}`,
  }));
  const bus: Option[] = structure.entities.flatMap((n) =>
    n.bus.map((b) => ({ value: b.code, label: `${b.code} · ${b.name}` })),
  );
  const drivers: Option[] = view.settings.drivers.map((d) => ({
    value: d.code,
    label: `${d.code} · ${en ? d.labelEn : d.labelFr}`,
  }));
  const codes = (prefix: string, list: readonly string[]): Option[] =>
    list.map((value) => ({ value, label: tc(`${prefix}.${value}`) }));
  return { accounts, entities, bus, drivers, codes, en };
}

export const FAMILIES = [
  'REVENUE',
  'OTHER_INCOME',
  'PURCHASES',
  'EXTERNAL',
  'TAXES',
  'PERSONNEL',
  'DEPRECIATION',
  'OTHER_EXPENSES',
  'FINANCIAL',
  'NON_RECURRING',
  'INCOME_TAX',
] as const;
export const SECTORS = [
  'HIGHER_EDUCATION',
  'HEALTH',
  'SERVICES',
  'INDUSTRY',
  'TRADE',
  'REAL_ESTATE',
  'HOLDING',
  'OTHER',
] as const;
