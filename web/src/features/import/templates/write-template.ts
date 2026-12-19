import { writePlainBook, type PlainCell } from '@/features/export/xlsx/plain-book';
import type { Template } from './templates';

/**
 * Writes the template as an .xlsx file laid out like the deliverables:
 * styled header row, frozen and filtered, then a notes sheet. A negative
 * example is a number, so that the formula neutralisation (CLAUDE.md §7)
 * never alters it.
 */
export async function writeTemplate(template: Template): Promise<Uint8Array> {
  const cell = (v: string | number): PlainCell =>
    typeof v === 'number'
      ? { value: v, format: Number.isInteger(v) && Math.abs(v) < 1000 ? 'int' : 'money2' }
      : { value: v };
  return writePlainBook(
    template.sheets.map((sheet, i) => {
      const [header = [], ...rows] = sheet.rows;
      return {
        name: sheet.name,
        header: header.map(String),
        rows: rows.map((r) => r.map(cell)),
        filter: i === 0,
        ...(i === 0 ? {} : { widths: [110] }),
      };
    }),
  );
}
