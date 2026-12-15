import type { ExportCell } from '@/backend/generated/ExportCell';
import type { PedagogyExport } from '@/backend/generated/PedagogyExport';
import { writePlainBook, type PlainCell } from '@/features/export/xlsx/plain-book';

type Translate = (key: string) => string;

/**
 * Value written in the workbook. Amounts are converted from integer cents
 * for display only: no calculation happens here (CLAUDE.md C5, C6).
 */
export function plainCell(cell: ExportCell, tr: Translate): PlainCell {
  switch (cell.t) {
    case 'TEXT':
      return { value: cell.v };
    case 'LABEL':
      return { value: tr(`pedagogy.export.${cell.v}`) };
    case 'MONEY':
      return { value: cell.v / 100, format: 'money2' };
    case 'HOURS':
      return { value: cell.v / 10_000, format: 'qty' };
    case 'COUNT':
      return { value: cell.v / 10_000, format: cell.v % 10_000 === 0 ? 'qtyWhole' : 'qty' };
    case 'RATIO':
      return { value: cell.v / 1_000_000, format: 'ratio' };
    case 'INT':
      return { value: cell.v, format: 'int' };
    default:
      return { value: null };
  }
}

/** File name derived from the imported workbook. */
export function exportFileName(source: string): string {
  const stem = source.replace(/\.[^.]+$/, '').replace(/[^\p{L}\p{N}_-]+/gu, '_');
  return `${stem}_export.xlsx`;
}

/**
 * Writes the sheets built by the core as an .xlsx file laid out like the
 * other deliverables (styled header, house number formats, frozen labels,
 * filters, print footer): values, never formulas.
 */
export async function writeExport(book: PedagogyExport, tr: Translate): Promise<Uint8Array> {
  const sheets = book.sheets.map((sheet) => {
    const first = sheet.rows[0] ?? [];
    const lead = first.findIndex((c) => c.t !== 'TEXT' && c.t !== 'LABEL' && c.t !== 'EMPTY');
    return {
      name: tr(`pedagogy.export.sheets.${sheet.key}`),
      header: sheet.header.map((c) => String(plainCell(c, tr).value ?? '')),
      rows: sheet.rows.map((r) => r.map((c) => plainCell(c, tr))),
      labelCols: Math.max(1, lead < 0 ? 1 : lead),
    };
  });
  return writePlainBook(sheets, {
    footer: { left: book.source, centre: tr('export.deliverable.confidential'), page: '&P / &N' },
  });
}
