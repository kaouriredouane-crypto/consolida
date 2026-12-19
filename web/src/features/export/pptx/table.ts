import type PptxGenJS from 'pptxgenjs';
import type { Unit } from '@/lib/format';
import type { XSheet } from '../document';
import type { Box } from './chart';
import { toneColor, tonedColumns } from '../tone';
import { BORDER, FONT, INK, SURFACE_2, TEXT_3 } from './palette';
import { cellText } from './units';

/** Rows of a table slide; longer tables continue on the next slides. */
export const ROWS_PER_SLIDE = 14;

/** Row indexes of each slide of a table (at least one, even when empty). */
export function tableChunks(rowCount: number, size = ROWS_PER_SLIDE): number[][] {
  const chunks: number[][] = [];
  for (let start = 0; start < rowCount; start += size)
    chunks.push(Array.from({ length: Math.min(size, rowCount - start) }, (_, i) => start + i));
  return chunks.length > 0 ? chunks : [[]];
}

/** Column widths: label columns wider, figures sharing the rest. */
export function columnWidths(sheet: XSheet, width: number): number[] {
  if (sheet.widths && sheet.widths.length === sheet.header.length) {
    const sum = sheet.widths.reduce((a, b) => a + b, 0);
    return sheet.widths.map((w) => (width * w) / sum);
  }
  const n = sheet.header.length;
  const labels = Math.min(sheet.labelCols, n);
  const figures = n - labels;
  const labelShare = figures === 0 ? 1 : labels === 1 ? 0.32 : 0.42;
  const labelW = (width * labelShare) / Math.max(labels, 1);
  const figureW = figures === 0 ? 0 : (width * (1 - labelShare)) / figures;
  return sheet.header.map((_, i) => (i < labels ? labelW : figureW));
}

/**
 * Native table, as the application draws it (DESIGN §6.9): no grid, small
 * capitals in the header over an ink rule, hairlines between rows, totals
 * on the darker surface and in bold, variances green or red, figures
 * right-aligned, unit stated above the table.
 */
export function addTable(slide: PptxGenJS.Slide, sheet: XSheet, rows: number[], box: Box, unit: Unit) {
  const toned = tonedColumns(sheet);
  const size = sheet.header.length > 8 ? 9 : sheet.header.length > 6 ? 10 : 11;
  const hair = { type: 'solid' as const, pt: 0.5, color: BORDER };
  const strong = { type: 'solid' as const, pt: 1, color: INK };
  const none = { type: 'none' as const };
  const head: PptxGenJS.TableRow = sheet.header.map((h, i) => ({
    text: h.toUpperCase(),
    options: {
      bold: true,
      color: TEXT_3,
      fontSize: size - 2,
      align: i < sheet.labelCols ? 'left' : 'right',
      valign: 'bottom',
      border: [none, none, { type: 'solid', pt: 1, color: INK }, none],
    },
  }));
  const body: PptxGenJS.TableRow[] = rows.map((r, ri) => {
    const bold = sheet.bold?.includes(r) ?? false;
    const last = ri === rows.length - 1;
    return (sheet.rows[r] ?? []).map((cell, i) => ({
      text: cellText(cell, unit),
      options: {
        bold,
        color: toneColor(cell, toned.has(i)),
        ...(bold ? { fill: { color: SURFACE_2 } } : {}),
        align: i < sheet.labelCols || cell.k === 'text' ? 'left' : 'right',
        border: [none, none, last ? strong : hair, none],
      },
    }));
  });
  const rowH = Math.min(0.4, box.h / (Math.max(rows.length, 1) + 1));
  slide.addTable([head, ...body], {
    ...box,
    colW: columnWidths(sheet, box.w),
    fontFace: FONT,
    fontSize: size,
    valign: 'middle',
    margin: [3, 6, 3, 6],
    rowH,
    autoPage: false,
  });
}
