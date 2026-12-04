import type { ExportContext } from '@/backend/generated/ExportContext';
import { neutralise, type XCell, type XPage } from './document';

type Translate = (key: string, values?: Record<string, string>) => string;

/** Number formats: whole currency units, negatives with a minus sign. */
export const MONEY_FORMAT = '#,##0;-#,##0;0';
export const PERCENT_FORMAT = '0.0%';

interface Plain {
  value: string | number | null;
  format?: string;
}

/** Value written in a cell: cents → currency units, basis points → ratio. */
export function plain(cell: XCell): Plain {
  switch (cell.k) {
    case 'text':
      return { value: neutralise(cell.v) };
    case 'money':
      return { value: cell.v / 100, format: MONEY_FORMAT };
    case 'bps':
      return { value: cell.v / 10_000, format: PERCENT_FORMAT };
    case 'qty':
      return { value: cell.v / 100, format: '#,##0.##' };
    case 'int':
      return { value: cell.v, format: '0' };
    default:
      return { value: null };
  }
}

/** Sheet names: at most 31 characters, no `[]:*?/\`, unique. */
export function sheetName(name: string, used: Set<string>): string {
  const base =
    name
      .replace(/[[\]:*?/\\]/g, ' ')
      .replace(/\s+/g, ' ')
      .trim()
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
      .replace(/[\u0300-\u036f]/g, '')
      .replace(/[^A-Za-z0-9]+/g, '_')
      .replace(/^_+|_+$/g, '');
  return `${[clean(holding), clean(page), generatedAt.slice(0, 10)].filter(Boolean).join('_')}.${ext}`;
}

/** Rows above every table: title, subtitle, source, blank line. */
const TOP = 4;

/**
 * Writes the pages as an .xlsx file (EX-E03): a cover sheet, then one
 * sheet per view, with number formats, frozen panes and filters. Values
 * only, never formulas.
 */
export async function writeXlsx(pages: XPage[], ctx: ExportContext, tr: Translate): Promise<Uint8Array> {
  const XLSX = await import('xlsx');
  const wb = XLSX.utils.book_new();
  const used = new Set<string>();
  /** Frozen panes per sheet, in order (the cover sheet freezes nothing). */
  const freezes: { x: number; y: number }[] = [{ x: 0, y: 0 }];

  const cover: (string | null)[][] = [
    [neutralise(ctx.holdingName)],
    [pages.map((p) => p.title).join(' · ')],
    [],
    [tr('export.cover.author'), neutralise(ctx.author)],
    [tr('export.cover.date'), ctx.generatedAt.slice(0, 16).replace('T', ' ')],
    [tr('export.cover.currency'), ctx.currency],
    [tr('export.cover.masked'), tr(ctx.maskNames ? 'export.cover.yes' : 'export.cover.no')],
    [],
    [tr('export.cover.contents')],
    ...pages.flatMap((p) => p.sheets.map((s) => [p.title, neutralise(s.name)])),
  ];
  const cs = XLSX.utils.aoa_to_sheet(cover);
  cs['!cols'] = [{ wch: 28 }, { wch: 60 }];
  XLSX.utils.book_append_sheet(wb, cs, sheetName(tr('export.cover.sheet'), used));

  for (const page of pages) {
    for (const sheet of page.sheets) {
      const body = sheet.rows.map((r) => r.map(plain));
      const aoa: (string | number | null)[][] = [
        [neutralise(sheet.title)],
        [neutralise(sheet.subtitle)],
        [neutralise(sheet.source)],
        [],
        sheet.header.map(neutralise),
        ...body.map((r) => r.map((c) => c.value)),
      ];
      const ws = XLSX.utils.aoa_to_sheet(aoa);
      body.forEach((r, ri) =>
        r.forEach((c, ci) => {
          const cell = ws[XLSX.utils.encode_cell({ r: TOP + 1 + ri, c: ci })] as { z?: string } | undefined;
          if (cell && c.format) cell.z = c.format;
        }),
      );
      const cols = Math.max(1, sheet.header.length);
      ws['!cols'] = Array.from({ length: cols }, (_, ci) => ({
        wch: Math.min(
          48,
          Math.max(
            ci < sheet.labelCols ? 14 : 12,
            String(sheet.header[ci] ?? '').length + 2,
            ...aoa.slice(TOP + 1, TOP + 201).map((r) => String(r[ci] ?? '').length + 2),
          ),
        ),
      }));
      freezes.push({ x: sheet.labelCols, y: TOP + 1 });
      if (sheet.rows.length > 0) {
        ws['!autofilter'] = {
          ref: XLSX.utils.encode_range({
            s: { r: TOP, c: 0 },
            e: { r: TOP + sheet.rows.length, c: cols - 1 },
          }),
        };
      }
      XLSX.utils.book_append_sheet(wb, ws, sheetName(sheet.name, used));
    }
  }
  const out = XLSX.write(wb, { type: 'array', bookType: 'xlsx' }) as ArrayBuffer;
  return freezePanes(XLSX.CFB, new Uint8Array(out), freezes);
}

/** XML of a frozen pane (ECMA-376 §18.3.1.66), or nothing. */
export function paneXml(x: number, y: number, encodeCell: (c: { r: number; c: number }) => string): string {
  if (x === 0 && y === 0) return '';
  const pane = x > 0 && y > 0 ? 'bottomRight' : y > 0 ? 'bottomLeft' : 'topRight';
  const attrs = [
    x > 0 ? `xSplit="${x}"` : '',
    y > 0 ? `ySplit="${y}"` : '',
    `topLeftCell="${encodeCell({ r: y, c: x })}"`,
    `activePane="${pane}"`,
    'state="frozen"',
  ].filter(Boolean);
  return `<pane ${attrs.join(' ')}/><selection pane="${pane}"/>`;
}

type Cfb = typeof import('xlsx').CFB;

/**
 * SheetJS Community does not write frozen panes: they are added to the
 * view of each sheet in the written package.
 */
function freezePanes(CFB: Cfb, bytes: Uint8Array, freezes: { x: number; y: number }[]): Uint8Array {
  const zip = CFB.read(bytes, { type: 'array' });
  const enc = new TextEncoder();
  const dec = new TextDecoder();
  const col = (c: number) => {
    let s = '';
    for (let n = c + 1; n > 0; n = Math.floor((n - 1) / 26)) s = String.fromCharCode(65 + ((n - 1) % 26)) + s;
    return s;
  };
  const encodeCell = ({ r, c }: { r: number; c: number }) => `${col(c)}${r + 1}`;
  freezes.forEach(({ x, y }, i) => {
    const pane = paneXml(x, y, encodeCell);
    if (!pane) return;
    const entry = CFB.find(zip, `/xl/worksheets/sheet${i + 1}.xml`);
    if (!entry?.content) return;
    const xml = dec.decode(entry.content as Uint8Array);
    const next = xml.replace(/<sheetView([^>]*?)\/>/, `<sheetView$1>${pane}</sheetView>`);
    entry.content = enc.encode(next) as unknown as typeof entry.content;
  });
  const out = CFB.write(zip, { type: 'array', fileType: 'zip' }) as ArrayBuffer | number[];
  return out instanceof ArrayBuffer ? new Uint8Array(out) : Uint8Array.from(out);
}
