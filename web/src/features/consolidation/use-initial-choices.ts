import { useMemo } from 'react';
import type { SettingsView } from '@/backend/generated/SettingsView';
import type { StructureView } from '@/backend/generated/StructureView';
import { defaultChoices, toRequest } from './controls';
import { useConsolidation } from './use-consolidation';

/**
 * Default months: the fiscal year, up to the last month with actuals so
 * that actuals and budgets are compared over the same months (EX-D00).
 */
export function useInitialChoices(view: SettingsView | undefined, structure: StructureView | undefined) {
  const base = useMemo(() => (view && structure ? defaultChoices(view, structure) : null), [view, structure]);
  const actual = base?.versions.find(
    (c) => view?.settings.versions.find((v) => v.code === c)?.kind === 'REALISE',
  );
  const probe = useConsolidation(
    base && actual
      ? toRequest({ ...base, versions: [actual] }, 'aggregated', false, [{ kind: 'PERIOD' }])
      : null,
  );
  if (!base) return null;
  if (!actual) return base;
  if (probe.isError) return base;
  if (!probe.data) return null;
  const last = probe.data.cells
    .filter((c) => c.values.some((v) => v !== 0))
    .map((c) => c.key[0] ?? '')
    .sort()
    .pop();
  return last && last >= base.from && last < base.to ? { ...base, to: last } : base;
}
