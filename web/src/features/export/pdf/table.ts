import type { Unit } from '@/lib/format';
import type { XSheet } from '../document';
import { toneColor, tonedColumns } from '../tone';
import { BORDER, INK, SURFACE_2, TEXT_3 } from '../pptx/palette';
import { columnWidths } from '../pptx/table';
import { cellText } from '../pptx/units';
import type { Box } from './chart';
import type { Painter, TextStyle } from './painter';

const PAD = 4;
const LINE = 1.25;

function style(sheet: XSheet): TextStyle {
  return { size: sheet.header.length > 8 ? 6.5 : sheet.header.length > 6 ? 7.5 : 8.5, color: INK };
}

/** Lines of each cell of a row (text wraps, figures stay on one line). */
function rowLines(p: Painter, sheet: XSheet, cells: string[], widths: number[], bold: boolean): string[][] {
  const s = { ...style(sheet), bold };
  return cells.map((text, i) => {
    const w = (widths[i] ?? 0) - 2 * PAD;
    const isText = sheet.rows[0]?.[i]?.k === 'text' || i < sheet.labelCols;
    return isText ? p.wrap(text, w, s, 4) : [p.fit(text, w, s)];
  });
}

const height = (lines: string[][], size: number) =>
  Math.max(1, ...lines.map((l) => l.length)) * size * LINE + 2 * PAD;

/** Splits the rows into pages that each fit `h` points under the header. */
export function paginate(
  p: Painter,
  sheet: XSheet,
  rows: number[],
  w: number,
  h: number,
  unit: Unit,
): number[][] {
  const widths = columnWidths(sheet, w);
  const size = style(sheet).size;
  const head = height(
    rowLines(
      p,
      sheet,
      sheet.header.map((h) => h.toUpperCase()),
      widths,
      true,
    ),
    size,
  );
  const pages: number[][] = [];
  let current: number[] = [];
  let used = head;
  for (const r of rows) {
    const cells = (sheet.rows[r] ?? []).map((c) => cellText(c, unit));
    const rh = height(rowLines(p, sheet, cells, widths, sheet.bold?.includes(r) ?? false), size);
    if (current.length > 0 && used + rh > h) {
      pages.push(current);
      current = [];
      used = head;
    }
    current.push(r);
    used += rh;
  }
  pages.push(current);
  return pages;
}

/**
 * Table as the application draws it (DESIGN §6.9): small capitals in the
 * header over an ink rule, hairlines, totals on the darker surface and in
 * bold, variances green or red, figures right-aligned.
 */
export function drawTable(p: Painter, sheet: XSheet, rows: number[], box: Box, unit: Unit): number {
  const widths = columnWidths(sheet, box.w);
  const base = style(sheet);
  const size = base.size;
  const toned = tonedColumns(sheet);
  const draw = (cells: string[], y: number, bold: boolean, row: number | null) => {
    const head = row === null;
    const lines = rowLines(p, sheet, cells, widths, bold);
    const h = height(lines, size);
    if (bold && !head) p.rect(box.x, y, box.w, h, SURFACE_2);
    let x = box.x;
    lines.forEach((cell, i) => {
      const w = widths[i] ?? 0;
      const right = i >= sheet.labelCols && (head || sheet.rows[0]?.[i]?.k !== 'text');
      const color = head ? TEXT_3 : toneColor(sheet.rows[row]?.[i], toned.has(i));
      cell.forEach((l, j) =>
        p.text(l, x + PAD, y + PAD + j * size * LINE, w - 2 * PAD, {
          ...base,
          bold,
          color,
          align: right ? 'right' : 'left',
        }),
      );
      x += w;
    });
    p.line(box.x, y + h, box.x + box.w, y + h, head ? INK : BORDER, head ? 0.9 : 0.4);
    return h;
  };
  const header = sheet.header.map((h) => h.toUpperCase());
  let y = box.y + draw(header, box.y, true, null);
  for (const r of rows) {
    const cells = (sheet.rows[r] ?? []).map((c) => cellText(c, unit));
    y += draw(cells, y, sheet.bold?.includes(r) ?? false, r);
  }
  return y - box.y;
}
