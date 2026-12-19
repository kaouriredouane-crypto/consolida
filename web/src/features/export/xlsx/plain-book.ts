import { Grid, type Value } from './grid';
import { finishPackage, footerText, type SheetFinish } from './package';
import { StyleBook, palette, type FormatName } from './styles';
import { sheetName } from '../write-xlsx';

/** One cell of a data workbook: a value and its number format. */
export interface PlainCell {
  value: Value;
  format?: FormatName;
}

/** One sheet of a data workbook: a header row, then the rows. */
export interface PlainSheet {
  name: string;
  header: string[];
  rows: PlainCell[][];
  /** Leading label columns, frozen with the header (1 by default). */
  labelCols?: number;
  /** Column widths in characters, when the computed ones do not suit. */
  widths?: number[];
  /** Filter buttons on the header (true by default; off for a notes sheet). */
  filter?: boolean;
}

export interface PlainBookOptions {
  /** Colour of the header row and tabs, without `#` (navy by default). */
  accent?: string;
  /** Left and centre sections of the printed footer. */
  footer?: { left: string; centre: string; page: string };
}

const NAVY = '1F3A5C';

const width = (sheet: PlainSheet, ci: number) =>
  sheet.widths?.[ci] ??
  Math.min(
    48,
    Math.max(
      10,
      String(sheet.header[ci] ?? '').length + 3,
      ...sheet.rows.slice(0, 200).map((r) => {
        const v = r[ci]?.value;
        return typeof v === 'number' ? Math.abs(v).toFixed(2).length * 1.3 + 3 : String(v ?? '').length + 2;
      }),
    ),
  );

/**
 * Data workbook laid out like the other deliverables (data files, import
 * templates): header in the holding colour, hairline rules, figures in
 * the house formats, frozen header and labels, filters, landscape print
 * with a footer. Values only, never formulas; text is neutralised and
 * cleaned by {@link Grid}.
 */
export async function writePlainBook(sheets: PlainSheet[], opts: PlainBookOptions = {}): Promise<Uint8Array> {
  const XLSX = await import('xlsx');
  const wb = XLSX.utils.book_new();
  const book = new StyleBook();
  const accent = opts.accent ?? NAVY;
  const st = palette(accent);
  const f = opts.footer;
  const footer = f ? `&L${footerText(f.left)}&C${footerText(f.centre)}&R${f.page}` : '';
  const finishes: SheetFinish[] = [];
  const used = new Set<string>();
  for (const sheet of sheets) {
    const g = new Grid();
    const cols = Math.max(1, sheet.header.length, ...sheet.rows.map((r) => r.length));
    const labels = Math.min(cols, sheet.labelCols ?? 1);
    for (let c = 0; c < cols; c++) {
      const numeric = sheet.rows.some((r) => typeof r[c]?.value === 'number');
      g.set(0, c, sheet.header[c] ?? '', book.id(st.head(numeric && c >= labels)));
    }
    g.height(0, 30);
    sheet.rows.forEach((row, ri) => {
      const last = ri === sheet.rows.length - 1;
      for (let c = 0; c < cols; c++) {
        const cell = row[c];
        const right = typeof cell?.value === 'number';
        const style = st.cell({
          ...(cell?.format ? { format: cell.format } : {}),
          bold: false,
          last,
          label: c < labels,
          right,
        });
        g.set(ri + 1, c, cell?.value ?? '', book.id(style), cell?.format);
      }
    });
    const ws = XLSX.utils.aoa_to_sheet(g.rows());
    for (const [ref, z] of g.formats) {
      const cell = ws[ref] as { z?: string } | undefined;
      if (cell) cell.z = z;
    }
    ws['!cols'] = Array.from({ length: cols }, (_, ci) => ({ wch: width(sheet, ci) }));
    ws['!rows'] = g.heights.map((hpt) => (hpt ? { hpt } : {}));
    if (sheet.rows.length > 0 && sheet.filter !== false) {
      ws['!autofilter'] = {
        ref: XLSX.utils.encode_range({ s: { r: 0, c: 0 }, e: { r: sheet.rows.length, c: cols - 1 } }),
      };
    }
    XLSX.utils.book_append_sheet(wb, ws, sheetName(sheet.name, used));
    finishes.push({ styles: g.styles, freeze: { x: labels, y: 1 }, tab: accent, footer });
  }
  const out = XLSX.write(wb, { type: 'array', bookType: 'xlsx', bookSST: true }) as ArrayBuffer;
  return finishPackage(XLSX.CFB, new Uint8Array(out), book, finishes);
}
