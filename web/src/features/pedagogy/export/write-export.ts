import type { ExportCell } from '@/backend/generated/ExportCell';
import type { PedagogyExport } from '@/backend/generated/PedagogyExport';

type Translate = (key: string) => string;

interface Plain {
  value: string | number | null;
  format?: string;
}

/**
 * Value written in the workbook. Amounts are converted from integer cents
 * for display only: no calculation happens here (CLAUDE.md C5, C6).
 */
export function plainCell(cell: ExportCell, tr: Translate): Plain {
  switch (cell.t) {
    case 'TEXT':
      return { value: cell.v };
    case 'LABEL':
      return { value: tr(`pedagogy.export.${cell.v}`) };
    case 'MONEY':
      return { value: cell.v / 100, format: '#,##0.00' };
    case 'HOURS':
      return { value: cell.v / 10_000, format: '#,##0.00' };
    case 'COUNT':
      return { value: cell.v / 10_000, format: '#,##0.##' };
    case 'RATIO':
      return { value: cell.v / 1_000_000, format: '0.00%' };
    case 'INT':
      return { value: cell.v, format: '0' };
    default:
      return { value: null };
  }
}

/** File name derived from the imported workbook. */
export function exportFileName(source: string): string {
  const stem = source.replace(/\.[^.]+$/, '').replace(/[^\p{L}\p{N}_-]+/gu, '_');
  return `${stem}_export.xlsx`;
}

/** Writes the sheets built by the core as an .xlsx file (values, no formula). */
export async function writeExport(book: PedagogyExport, tr: Translate): Promise<Uint8Array> {
  const XLSX = await import('xlsx');
  const wb = XLSX.utils.book_new();
  const used = new Set<string>();
  for (const sheet of book.sheets) {
    const rows = [sheet.header, ...sheet.rows].map((r) => r.map((c) => plainCell(c, tr)));
    const ws = XLSX.utils.aoa_to_sheet(rows.map((r) => r.map((c) => c.value)));
    rows.forEach((r, ri) =>
      r.forEach((c, ci) => {
        const cell = ws[XLSX.utils.encode_cell({ r: ri, c: ci })] as { z?: string } | undefined;
        if (cell && c.format) cell.z = c.format;
      }),
    );
    ws['!cols'] = (rows[0] ?? []).map((_, ci) => ({
      wch: Math.min(40, Math.max(8, ...rows.slice(0, 200).map((r) => String(r[ci]?.value ?? '').length + 2))),
    }));
    ws['!freeze'] = { xSplit: 0, ySplit: 1 };
    let name = tr(`pedagogy.export.sheets.${sheet.key}`)
      .replace(/[[\]:*?/\\]/g, ' ')
      .slice(0, 31)
      .trim();
    while (used.has(name)) name = `${name.slice(0, 29)}_${used.size}`;
    used.add(name);
    XLSX.utils.book_append_sheet(wb, ws, name);
  }
  const out = XLSX.write(wb, { type: 'array', bookType: 'xlsx' }) as ArrayBuffer;
  return new Uint8Array(out);
}
