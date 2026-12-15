import type { ExportContext } from '@/backend/generated/ExportContext';
import type { XPage } from './document';
import { Grid } from './xlsx/grid';
import { C0, coverSheet, HEADER_ROW, viewSheet } from './xlsx/sheets';
import { finishPackage, footerText, xmlSafe, type SheetFinish } from './xlsx/package';
import { StyleBook, palette } from './xlsx/styles';
import { hex } from './pptx/palette';

export { paneXml } from './xlsx/package';
export { plain } from './xlsx/grid';
export { HEADER_ROW } from './xlsx/sheets';

type Translate = (key: string, values?: Record<string, string>) => string;

/** Sheet names: at most 31 characters, no `[]:*?/\`, unique. */
export function sheetName(name: string, used: Set<string>): string {
  const base =
    xmlSafe(name)
      .replace(/[[\]:*?/\\]/g, ' ')
      .replace(/\s+/g, ' ')
      .trim()
      // Excel refuses a sheet name that starts or ends with an apostrophe.
      .replace(/^'+|'+$/g, '')
      .slice(0, 31) || 'Feuille';
  let out = base;
  for (let i = 2; used.has(out.toLowerCase()); i++) out = `${base.slice(0, 31 - String(i).length - 1)} ${i}`;
  used.add(out.toLowerCase());
  return out;
}

/**
 * File name: holding, page and date, in plain ASCII (accents removed) so
 * that every file system and browser keeps it as given.
 */
export function fileName(holding: string, page: string, generatedAt: string, ext: string): string {
  const clean = (s: string) =>
    s
      .normalize('NFD')
      .replace(/[̀-ͯ]/g, '')
      .replace(/[^A-Za-z0-9]+/g, '_')
      .replace(/^_+|_+$/g, '');
  return `${[clean(holding), clean(page), generatedAt.slice(0, 10)].filter(Boolean).join('_')}.${ext}`;
}

/**
 * Writes the pages as an .xlsx file (EX-E03) laid out as a deliverable: a
 * cover sheet with linked contents, then one sheet per view with its
 * message title, subtitle, unit, styled table (totals shaded, negatives in
 * parentheses) and source; frozen header, filters, landscape print fitted
 * to the width with a confidential footer. Values only, never formulas.
 */
export async function writeXlsx(pages: XPage[], ctx: ExportContext, tr: Translate): Promise<Uint8Array> {
  const XLSX = await import('xlsx');
  const wb = XLSX.utils.book_new();
  const used = new Set<string>();
  const accent = hex(ctx.accent);
  const book = new StyleBook();
  const st = palette(accent);
  const finishes: SheetFinish[] = [];
  const footer = `&L${footerText(ctx.holdingName)}&C${footerText(tr('export.deliverable.confidential'))}&R${tr('export.pdf.page', { n: '&P', total: '&N' })}`;

  const coverName = sheetName(tr('export.deliverable.agenda'), used);
  const names = pages.map((p) => p.sheets.map((s) => sheetName(s.name, used)));

  const add = (
    g: Grid,
    name: string,
    cols: number[],
    finish: Omit<SheetFinish, 'styles' | 'footer'>,
    filter?: string,
  ) => {
    const ws = XLSX.utils.aoa_to_sheet(g.rows());
    for (const [ref, z] of g.formats) {
      const cell = ws[ref] as { z?: string } | undefined;
      if (cell) cell.z = z;
    }
    for (const [ref, target] of g.links) {
      const cell = ws[ref] as { l?: { Target: string } } | undefined;
      if (cell) cell.l = { Target: target };
    }
    ws['!cols'] = cols.map((wch) => ({ wch }));
    ws['!rows'] = g.heights.map((hpt) => (hpt ? { hpt } : {}));
    ws['!merges'] = g.merges;
    if (filter) ws['!autofilter'] = { ref: filter };
    XLSX.utils.book_append_sheet(wb, ws, name);
    finishes.push({ ...finish, styles: g.styles, footer });
  };

  const cover = new Grid();
  add(cover, coverName, coverSheet(cover, pages, names, st, book, ctx, tr).cols, { freeze: { x: 0, y: 0 } });
  pages.forEach((page, pi) =>
    page.sheets.forEach((sheet, si) => {
      const g = new Grid();
      const { cols, last, end } = viewSheet(g, sheet, page, st, book, ctx, tr, coverName);
      const filter =
        sheet.rows.length > 0
          ? XLSX.utils.encode_range({ s: { r: HEADER_ROW, c: C0 }, e: { r: end, c: last } })
          : undefined;
      add(
        g,
        names[pi]?.[si] ?? sheet.name,
        cols,
        { freeze: { x: C0 + sheet.labelCols, y: HEADER_ROW + 1 }, tab: accent },
        filter,
      );
    }),
  );
  wb.Workbook = {
    Names: finishes.slice(1).map((_, i) => ({
      Name: '_xlnm.Print_Titles',
      Sheet: i + 1,
      Ref: `'${(wb.SheetNames[i + 1] ?? '').replace(/'/g, "''")}'!$${HEADER_ROW + 1}:$${HEADER_ROW + 1}`,
    })),
  };
  const out = XLSX.write(wb, { type: 'array', bookType: 'xlsx', bookSST: true }) as ArrayBuffer;
  return finishPackage(XLSX.CFB, new Uint8Array(out), book, finishes);
}
