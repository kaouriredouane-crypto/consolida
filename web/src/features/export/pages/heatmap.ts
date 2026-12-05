import type { HeatmapCell } from '@/backend/generated/HeatmapCell';
import type { HeatmapReport } from '@/backend/generated/HeatmapReport';
import { bps, money, text, type XCell, type XPage, type XSheet } from '../document';
import type { Kit } from '../kit';

/** D04 — heat map: variances, then variances in %, by entity (or BU) and family. */
export function heatmapPage(r: HeatmapReport, kit: Kit, key: string, source: string): XPage {
  const rowLabel = (code: string, entity: string) =>
    r.rowsBy === 'BU' ? `${kit.labels.entity(entity)} · ${kit.labels.bu(code)}` : kit.labels.entity(code);
  const header = [
    kit.tr(r.rowsBy === 'BU' ? 'common.bu' : 'common.entity'),
    ...r.columns.map((c) => kit.labels.family(c)),
    kit.tr('heatmap.total'),
  ];
  const sheet = (name: string, title: string, cell: (c: HeatmapCell) => XCell): XSheet => ({
    name,
    title,
    subtitle: kit.scope(kit.tr('heatmap.measure')),
    source,
    header,
    rows: [
      ...r.rows.map((row) => [text(rowLabel(row.code, row.entity)), ...row.cells.map(cell), cell(row.total)]),
      [text(kit.tr('common.total')), ...r.totals.map(cell), cell(r.total)],
    ],
    labelCols: 1,
    bold: [r.rows.length],
  });
  return {
    page: 'HEATMAP',
    title: kit.tr('heatmap.title'),
    sheets: [
      sheet(kit.tr('common.variance'), kit.headline(r.headline, key), (c) =>
        c.status === 'EMPTY' ? { k: 'empty' } : money(c.variance),
      ),
      sheet(
        kit.tr('common.variancePct'),
        kit.tr('heatmap.hint', { reference: r.reference, compare: r.compare }),
        (c) => (c.status === 'EMPTY' ? { k: 'empty' } : bps(c.varianceBps)),
      ),
    ],
  };
}
