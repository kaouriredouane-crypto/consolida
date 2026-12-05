import { keepPreviousData, useQuery } from '@tanstack/react-query';
import { useCallback } from 'react';
import type { ConsolidationRequest } from '@/backend/generated/ConsolidationRequest';
import type { DrillRequest } from '@/backend/generated/DrillRequest';
import type { DrillResult } from '@/backend/generated/DrillResult';
import type { ResultCube } from '@/backend/generated/ResultCube';
import type { SettingsView } from '@/backend/generated/SettingsView';
import type { StructureView } from '@/backend/generated/StructureView';
import { useCodeT } from '@/lib/i18n-helpers';
import { rpc } from '@/project/use-project';

/** Codes of the system lines added by the engine (Rust `LINE_*`). */
export const SYSTEM_LINES = ['IC_DIFF', 'ALLOCATED'] as const;

/** Runs a consolidation query in the core (cached there too). */
export function useConsolidation(request: ConsolidationRequest | null) {
  return useQuery({
    queryKey: ['consolidation', request],
    queryFn: () => rpc<ResultCube>({ cmd: 'consolidate', args: request as ConsolidationRequest }),
    enabled: request !== null && request.versions.length > 0,
    placeholderData: keepPreviousData,
  });
}

/** Source lines of one cell (CLAUDE.md §6.8). */
export function useDrill(request: DrillRequest | null) {
  return useQuery({
    queryKey: ['consolidation-drill', request],
    queryFn: () => rpc<DrillResult>({ cmd: 'drill', args: request as DrillRequest }),
    enabled: request !== null,
  });
}

export interface Labels {
  entity: (code: string) => string;
  bu: (code: string) => string;
  account: (code: string) => string;
  family: (code: string) => string;
  version: (code: string) => string;
  /** Name of a KPI: the library card, or a custom KPI of the settings. */
  kpi: (code: string) => string;
}

/** Display labels of the codes returned by the core. */
export function useLabels(view: SettingsView, structure: StructureView): Labels {
  const { tc, i18n } = useCodeT();
  const en = i18n.language === 'en';
  const entity = useCallback(
    (code: string) => structure.entities.find((n) => n.entity.code === code)?.entity.name ?? code,
    [structure],
  );
  const bu = useCallback(
    (code: string) => structure.entities.flatMap((n) => n.bus).find((b) => b.code === code)?.name ?? code,
    [structure],
  );
  const account = useCallback(
    (code: string) => {
      if ((SYSTEM_LINES as readonly string[]).includes(code)) return tc(`consolidation.lines.${code}`);
      const a = view.settings.accounts.find((x) => x.code === code);
      return a ? `${a.code} · ${en ? a.labelEn : a.labelFr}` : code;
    },
    [view, en, tc],
  );
  const family = useCallback(
    (code: string) =>
      (SYSTEM_LINES as readonly string[]).includes(code)
        ? tc(`consolidation.lines.${code}`)
        : tc(`families.${code}`),
    [tc],
  );
  const version = useCallback(
    (code: string) => view.settings.versions.find((v) => v.code === code)?.label ?? code,
    [view],
  );
  const kpi = useCallback(
    (code: string) => {
      const k = view.settings.customKpis.find((x) => x.code === code);
      if (k) return en ? k.labelEn : k.labelFr;
      return tc(`kpiLibrary.${code}.label`, { defaultValue: code });
    },
    [view, en, tc],
  );
  return { entity, bu, account, family, version, kpi };
}
