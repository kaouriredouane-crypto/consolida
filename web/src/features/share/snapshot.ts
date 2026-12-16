import type { ExportContext } from '@/backend/generated/ExportContext';
import { cascadeGeometry } from '@/components/charts/waterfall-geometry';
import { formatAmount, formatMoney, type Unit } from '@/lib/format';
import type { XCell, XChart, XPage, XSheet } from '@/features/export/document';
import { chartAmounts } from '@/features/export/pptx/chart';
import { cellText, moneyAmounts, plotted, tableUnitFor, unitFor } from '@/features/export/pptx/units';

import type { ShareCell, ShareChart, ShareSheet, ShareSnapshot } from './snapshot-types';

export type * from './snapshot-types';

type Translate = (key: string, values?: Record<string, string>) => string;

/** Rows kept per table: the longest reports stay readable on a phone. */
export const MAX_SHARE_ROWS = 2_000;

function cell(c: XCell, unit: Unit): ShareCell {
  const t = cellText(c, unit);
  if (c.k === 'money') return { t, x: formatMoney(c.v), n: true };
  if (c.k === 'text' || c.k === 'empty') return { t };
  return { t, n: true };
}

function chart(c: Exclude<XChart, { kind: 'flow' }>, tr: Translate): ShareChart {
  const unit = unitFor(chartAmounts(c));
  const unitText = tr(`units.${unit}`);
  if (c.kind === 'cascade') {
    const bars = cascadeGeometry(c.steps);
    return {
      kind: 'cascade',
      unit: unitText,
      bars: bars.map((b, i) => ({
        label: c.labels[i] ?? '',
        base: plotted(b.base, unit) ?? 0,
        value: plotted(b.value, unit) ?? 0,
        tone: b.tone,
        text: formatAmount(b.signed, unit),
      })),
    };
  }
  return {
    kind: c.kind,
    unit: unitText,
    categories: c.categories,
    series: c.series.map((s) => ({
      name: s.name,
      values: s.values.map((v) => plotted(v, unit)),
      texts: s.values.map((v) => (v === null ? '' : formatAmount(v, unit))),
    })),
  };
}

function sheet(s: XSheet, tr: Translate): ShareSheet {
  const amounts = moneyAmounts(s.rows);
  const unit = tableUnitFor(amounts);
  const bold = new Set(s.bold ?? []);
  return {
    title: s.title,
    subtitle: s.subtitle,
    source: s.source,
    unitNote: amounts.length ? tr('export.unitNote', { unit: tr(`units.${unit}`) }) : '',
    header: s.header,
    labelCols: s.labelCols,
    rows: s.rows.slice(0, MAX_SHARE_ROWS).map((r, i) => ({
      cells: r.map((c) => cell(c, unit)),
      ...(bold.has(i) ? { bold: true as const } : {}),
    })),
    // The viewer has no flow diagram: a flow view is shared as its table.
    ...(s.chart && s.chart.kind !== 'flow' ? { chart: chart(s.chart, tr) } : {}),
  };
}

export function toSnapshot(
  pages: XPage[],
  ctx: ExportContext,
  info: { title: string; lang: 'fr' | 'en'; expiresMs: number },
  tr: Translate,
): ShareSnapshot {
  return {
    v: 1,
    lang: info.lang,
    title: info.title,
    holding: ctx.holdingName,
    accent: ctx.accent,
    author: ctx.author,
    generatedAt: ctx.generatedAt,
    expiresMs: info.expiresMs,
    pages: pages.map((p) => ({ title: p.title, sheets: p.sheets.map((s) => sheet(s, tr)) })),
  };
}
