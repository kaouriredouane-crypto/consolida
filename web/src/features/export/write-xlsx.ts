import type { ExportContext } from '@/backend/generated/ExportContext';
import type { XPage, XSheet } from './document';
import { assumptionsSheet, inputRef, inputsRange, type Input } from './xlsx/assumptions';
import { key, sheetFormulas } from './xlsx/formulas';
import { Grid } from './xlsx/grid';
import { C0, coverSheet, HEADER_ROW, viewSheet } from './xlsx/sheets';
import { cellRef, finishPackage, footerText, xmlSafe, type SheetFinish } from './xlsx/package';
import { INPUT_FILL, StyleBook, palette } from './xlsx/styles';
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

/** Defined name of a view's table: letters, digits and `_`, never a cell reference. */
function tableName(n: number, sheet: string): string {
  const slug = sheet
    .normalize('NFD')
    .replace(/[̀-ͯ]/g, '')
    .replace(/[^A-Za-z0-9]+/g, '_')
    .replace(/^_+|_+$/g, '')
    .slice(0, 40);
  return `Vue${String(n).padStart(2, '0')}_${slug || 'Tableau'}`;
}

/** Label of a table row: its label columns, after those of its parents in an indented table. */
function rowLabel(sheet: XSheet, ri: number): string {
  const first = (r: number) => {
    const c = sheet.rows[r]?.[0];
    return c?.k === 'text' ? c.v : '';
  };
  const depth = (r: number) => /^ */.exec(first(r))?.[0].length ?? 0;
  const own = (sheet.rows[ri] ?? [])
    .slice(0, sheet.labelCols)
    .flatMap((c) => (c.k === 'text' ? [c.v.trim()] : []))
    .join(' · ');
  const path = [own];
  for (let r = ri - 1, d = depth(ri); r >= 0 && d > 0; r--)
    if (depth(r) < d) {
      path.unshift(first(r).trim());
      d = depth(r);
    }
  return path.join(' › ');
}

/**
 * Writes the pages as an .xlsx file (EX-E03) laid out as a deliverable: a
 * cover sheet with linked contents, then one sheet per view with its
 * message title, subtitle, unit, styled table (totals shaded, negatives in
 * parentheses) and source; frozen header, filters, landscape print fitted
 * to the width with a confidential footer. Variances, rates, totals and
 * balances are formulas whose cached result is the core's value; the
 * amounts they read are gathered in a « Hypothèses » sheet, and variances
 * are coloured by sign (decision of the owner, 15/12/2026).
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
    for (const [ref, f] of g.formulas) {
      const cell = ws[ref] as { f?: string; t?: string; v?: unknown } | undefined;
      if (!cell) continue;
      cell.f = f;
      // An empty result (rate on a zero reference) is left to Excel: a
      // formula with a shared-string result is outside the standard.
      if (cell.v === '') {
        cell.t = 'z';
        delete cell.v;
      }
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

  const body = (ri: number, ci: number) => cellRef(HEADER_ROW + 1 + ri, C0 + ci);
  const calcs = pages.map((p) => p.sheets.map((s) => sheetFormulas(s, body)));
  const inputs: Input[] = [];
  const inputAt = new Map<string, number>();
  pages.forEach((p, pi) =>
    p.sheets.forEach((s, si) => {
      for (const k of calcs[pi]?.[si]?.inputs ?? []) {
        const [ri = 0, ci = 0] = k.split(':').map(Number);
        const cell = s.rows[ri]?.[ci];
        if (!cell) continue;
        inputAt.set(`${pi}/${si}/${k}`, inputs.length);
        inputs.push({
          sheet: names[pi]?.[si] ?? s.name,
          label: rowLabel(s, ri),
          column: s.header[ci] ?? '',
          cell,
        });
      }
    }),
  );
  const assumptions = inputs.length > 0 ? sheetName(tr('export.assumptions.sheet'), used) : undefined;
  const definedNames: { Name: string; Ref: string; Sheet?: number }[] = [];

  const cover = new Grid();
  const coverCols = coverSheet(cover, pages, names, st, book, ctx, tr, assumptions).cols;
  add(cover, coverName, coverCols, { freeze: { x: 0, y: 0 } });
  pages.forEach((page, pi) =>
    page.sheets.forEach((sheet, si) => {
      const g = new Grid();
      const { cols, last, end } = viewSheet(g, sheet, page, st, book, ctx, tr, coverName);
      const calc = calcs[pi]?.[si];
      for (const [k, f] of calc?.formulas ?? []) {
        const [ri = 0, ci = 0] = k.split(':').map(Number);
        g.formula(HEADER_ROW + 1 + ri, C0 + ci, f);
      }
      sheet.rows.forEach((row, ri) =>
        row.forEach((_, ci) => {
          const n = inputAt.get(`${pi}/${si}/${key(ri, ci)}`);
          if (n !== undefined && assumptions)
            g.formula(HEADER_ROW + 1 + ri, C0 + ci, inputRef(assumptions, n));
        }),
      );
      const rows = sheet.rows.length;
      const toned =
        rows > 0 ? calc?.toned.map((ci) => `${body(0, ci)}:${body(rows - 1, ci)}`).join(' ') : undefined;
      const name = names[pi]?.[si] ?? sheet.name;
      if (rows > 0)
        definedNames.push({
          Name: tableName(definedNames.length + 1, name),
          Ref: `'${name.replace(/'/g, "''")}'!$${cellRef(HEADER_ROW, C0).replace(/(\d+)$/, '$$$1')}:$${body(rows - 1, sheet.header.length - 1).replace(/(\d+)$/, '$$$1')}`,
        });
      const filter =
        sheet.rows.length > 0
          ? XLSX.utils.encode_range({ s: { r: HEADER_ROW, c: C0 }, e: { r: end, c: last } })
          : undefined;
      add(
        g,
        name,
        cols,
        { freeze: { x: C0 + sheet.labelCols, y: HEADER_ROW + 1 }, tab: accent, ...(toned ? { toned } : {}) },
        filter,
      );
    }),
  );
  if (assumptions) {
    const g = new Grid();
    const { cols, last, end } = assumptionsSheet(g, inputs, st, book, ctx, tr, coverName);
    const filter = XLSX.utils.encode_range({ s: { r: HEADER_ROW, c: C0 }, e: { r: end, c: last } });
    add(g, assumptions, cols, { freeze: { x: 0, y: HEADER_ROW + 1 }, tab: INPUT_FILL }, filter);
    definedNames.push({ Name: 'Hypotheses_Montants', Ref: inputsRange(assumptions, inputs.length) });
  }
  wb.Workbook = {
    Names: [
      ...definedNames,
      ...finishes.slice(1).map((_, i) => ({
        Name: '_xlnm.Print_Titles',
        Sheet: i + 1,
        Ref: `'${(wb.SheetNames[i + 1] ?? '').replace(/'/g, "''")}'!$${HEADER_ROW + 1}:$${HEADER_ROW + 1}`,
      })),
    ],
  };
  const out = XLSX.write(wb, { type: 'array', bookType: 'xlsx', bookSST: true }) as ArrayBuffer;
  return finishPackage(XLSX.CFB, new Uint8Array(out), book, finishes);
}
