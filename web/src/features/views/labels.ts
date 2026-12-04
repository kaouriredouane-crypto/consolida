import { useCallback } from 'react';
import type { Dim } from '@/backend/generated/Dim';
import type { SettingsView } from '@/backend/generated/SettingsView';
import type { ViewColumn } from '@/backend/generated/ViewColumn';
import type { ViewRow } from '@/backend/generated/ViewRow';
import type { Labels } from '@/features/consolidation/use-consolidation';
import { formatAmount, formatBps, formatPeriod, type Unit } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';

/** Labels and formats of a view result. */
export function useViewLabels(view: SettingsView, labels: Labels, unit: Unit) {
  const { t, i18n } = useCodeT();
  const dimValue = useCallback(
    (d: Dim, code: string) => {
      switch (d.kind) {
        case 'FAMILY':
          return labels.family(code);
        case 'ACCOUNT':
          return labels.account(code);
        case 'ENTITY':
          return labels.entity(code);
        case 'BU':
          return labels.bu(code);
        case 'AXIS':
          return code
            ? (view.settings.axes.find((a) => a.code === d.code)?.values.find((v) => v.code === code)
                ?.label ?? code)
            : t('lines.unassigned');
        default:
          return code;
      }
    },
    [labels, view, t],
  );
  const dimTitle = useCallback(
    (d: Dim) =>
      d.kind === 'AXIS'
        ? t('views.dims.AXIS', { axis: view.settings.axes.find((a) => a.code === d.code)?.name ?? d.code })
        : t(`views.dims.${d.kind as 'FAMILY' | 'ACCOUNT' | 'ENTITY' | 'BU'}`),
    [view, t],
  );
  const rowLabel = useCallback(
    (dims: Dim[], row: ViewRow) => row.key.map((k, i) => (dims[i] ? dimValue(dims[i], k) : k)).join(' · '),
    [dimValue],
  );
  const columnLabel = useCallback(
    (c: ViewColumn, names: { reference: string; compare: string }) => {
      if (c.key === c.measure) {
        if (c.measure === 'REFERENCE') return names.reference;
        if (c.measure === 'COMPARE') return names.compare;
        return t(`views.measureKinds.${c.measure}`);
      }
      return formatPeriod(c.key, i18n.language, 'short');
    },
    [t, i18n.language],
  );
  const value = useCallback(
    (c: ViewColumn, v: number | null) => {
      if (v === null) return '—';
      if (c.measure === 'VARIANCE_PCT') return formatBps(v, { signed: true });
      if (c.measure === 'VARIANCE') return `${v > 0 ? '+' : ''}${formatAmount(v, unit)}`;
      return formatAmount(v, unit);
    },
    [unit],
  );
  return { dimTitle, dimValue, rowLabel, columnLabel, value };
}
