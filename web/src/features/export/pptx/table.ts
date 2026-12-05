import type PptxGenJS from 'pptxgenjs';
import type { Unit } from '@/lib/format';
import type { XSheet } from '../document';
import type { Box } from './chart';
import { BORDER, FONT, INK, SURFACE_2, TEXT_2 } from './palette';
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
 * Native table (DESIGN §6.9): figures right-aligned, unit stated above
 * the table, balances and totals in bold, light row separators.
 */
export function addTable(
  slide: PptxGenJS.Slide,
  sheet: XSheet,
  rows: number[],
  box: Box,
  unit: Unit,
  accent: string,
) {
  const size = sheet.header.length > 8 ? 8 : sheet.header.length > 6 ? 9 : 10;
  const line = { type: 'solid' as const, pt: 0.5, color: BORDER };
  const none = { type: 'none' as const };
  const head: PptxGenJS.TableRow = sheet.header.map((h, i) => ({
    text: h,
    options: {
      bold: true,
      color: TEXT_2,
      fill: { color: SURFACE_2 },
      align: i < sheet.labelCols ? 'left' : 'right',
      border: [none, none, { type: 'solid', pt: 1.25, color: accent }, none],
    },
  }));
  const body: PptxGenJS.TableRow[] = rows.map((r) => {
    const bold = sheet.bold?.includes(r) ?? false;
    return (sheet.rows[r] ?? []).map((cell, i) => ({
      text: cellText(cell, unit),
      options: {
        bold,
        color: INK,
        align: i < sheet.labelCols || cell.k === 'text' ? 'left' : 'right',
        border: [none, none, line, none],
      },
    }));
  });
  slide.addTable([head, ...body], {
    ...box,
    colW: columnWidths(sheet, box.w),
    fontFace: FONT,
    fontSize: size,
    valign: 'middle',
    margin: [2, 6, 2, 6],
    rowH: Math.min(0.32, box.h / (ROWS_PER_SLIDE + 1)),
    autoPage: false,
  });
}
