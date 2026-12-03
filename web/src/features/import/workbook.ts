import type * as XLSXTypes from 'xlsx';

/** Largest file accepted (CLAUDE.md §7: 100 MB by default). */
export const MAX_FILE_BYTES = 100 * 1024 * 1024;
/** Same limit as the core (`import::MAX_ROWS`); refused before parsing. */
const MAX_ROWS = 2_000_000;
/** Cells per sheet, against decompression bombs (a 100 MB zip can claim far more). */
const MAX_CELLS = 30_000_000;

export interface SheetGrid {
  name: string;
  /** Cells as text, row by row; numbers in JS notation, dates as `AAAA-MM-JJ`. */
  rows: string[][];
}

export interface Workbook {
  sheets: SheetGrid[];
  sha256: string;
}

/** Error carrying an i18n key (`import.read.*`). */
export class ReadError extends Error {
  constructor(public readonly key: string) {
    super(key);
  }
}

const EXTENSIONS = ['xlsx', 'xlsm', 'xls', 'ods', 'csv', 'txt'] as const;

export function extensionOf(name: string): string {
  return name.slice(name.lastIndexOf('.') + 1).toLowerCase();
}

export function acceptedFile(name: string): boolean {
  return (EXTENSIONS as readonly string[]).includes(extensionOf(name));
}

async function sha256(data: ArrayBuffer): Promise<string> {
  if (!globalThis.crypto?.subtle) throw new ReadError('import.read.noCrypto');
  const digest = await globalThis.crypto.subtle.digest('SHA-256', data);
  return Array.from(new Uint8Array(digest), (b) => b.toString(16).padStart(2, '0')).join('');
}

/** CSV text: strict UTF-8 (with or without BOM), otherwise Windows-1252. */
export function decodeText(data: ArrayBuffer): string {
  try {
    return new TextDecoder('utf-8', { fatal: true }).decode(data).replace(/^\uFEFF/, '');
  } catch {
    return new TextDecoder('windows-1252').decode(data);
  }
}

/** Field separator of a CSV: the most frequent of `;`, tab, `,` and `|` outside quotes. */
export function detectSeparator(text: string): string {
  const sample = text.split(/\r?\n/, 20).join('\n');
  const counts = new Map<string, number>([
    [';', 0],
    ['\t', 0],
    [',', 0],
    ['|', 0],
  ]);
  let quoted = false;
  for (const ch of sample) {
    if (ch === '"') quoted = !quoted;
    else if (!quoted && counts.has(ch)) counts.set(ch, (counts.get(ch) ?? 0) + 1);
  }
  let best = ';';
  let max = 0;
  for (const [sep, n] of counts) {
    if (n > max) {
      best = sep;
      max = n;
    }
  }
  return best;
}

const pad = (n: number) => String(n).padStart(2, '0');

/** A cell value as text; the core parses numbers, periods and dates. */
export function cellText(value: unknown): string {
  if (value === null || value === undefined) return '';
  if (value instanceof Date) {
    if (Number.isNaN(value.getTime())) return '';
    return `${value.getFullYear()}-${pad(value.getMonth() + 1)}-${pad(value.getDate())}`;
  }
  if (typeof value === 'number') return Number.isFinite(value) ? String(value) : '';
  if (typeof value === 'boolean') return value ? 'TRUE' : 'FALSE';
  return String(value).trim();
}

function toGrid(XLSX: typeof XLSXTypes, name: string, ws: XLSXTypes.WorkSheet): SheetGrid {
  const ref = ws['!ref'];
  if (!ref) return { name, rows: [] };
  const range = XLSX.utils.decode_range(ref);
  const height = range.e.r - range.s.r + 1;
  const width = range.e.c - range.s.c + 1;
  if (height > MAX_ROWS) throw new ReadError('import.read.tooManyRows');
  if (height * width > MAX_CELLS) throw new ReadError('import.read.tooLarge');
  // Values, never formulas: cached results only (formulas are never evaluated).
  const raw = XLSX.utils.sheet_to_json<unknown[]>(ws, { header: 1, raw: true, defval: '', blankrows: true });
  const rows = raw.map((r) => r.map(cellText));
  // Merged cells: the value of the top-left cell fills the whole area, so a
  // header merged over several months still names each of them.
  for (const m of ws['!merges'] ?? []) {
    const value = rows[m.s.r - range.s.r]?.[m.s.c - range.s.c] ?? '';
    for (let r = m.s.r; r <= m.e.r; r += 1) {
      const row = rows[r - range.s.r];
      if (!row) continue;
      for (let c = m.s.c; c <= m.e.c; c += 1) {
        const i = c - range.s.c;
        while (row.length <= i) row.push('');
        if (!row[i]) row[i] = value;
      }
    }
  }
  // Leading empty columns or rows are kept so that row and column numbers
  // match the spreadsheet.
  const lead = (n: number) => Array.from({ length: n }, () => '');
  const shifted = rows.map((r) => [...lead(range.s.c), ...r]);
  return { name, rows: [...Array.from({ length: range.s.r }, () => [] as string[]), ...shifted] };
}

/**
 * Reads a workbook (xlsx, xlsm, xls, ods, csv) into text grids. Macros are
 * ignored and formulas never evaluated; sizes are checked first.
 */
export async function readWorkbook(data: ArrayBuffer, fileName: string): Promise<Workbook> {
  if (data.byteLength > MAX_FILE_BYTES) throw new ReadError('import.read.tooBig');
  if (data.byteLength === 0) throw new ReadError('import.read.empty');
  if (!acceptedFile(fileName)) throw new ReadError('import.read.format');
  const hash = await sha256(data);
  const XLSX = await import('xlsx');
  const ext = extensionOf(fileName);
  const common = {
    cellFormula: false,
    cellHTML: false,
    cellStyles: false,
    bookVBA: false,
    sheetRows: MAX_ROWS + 1,
  };
  let wb: XLSXTypes.WorkBook;
  try {
    if (ext === 'csv' || ext === 'txt') {
      const text = decodeText(data);
      // raw: texts stay as typed (« 1 234,50 »), the core reads them.
      wb = XLSX.read(text, { ...common, type: 'string', raw: true, FS: detectSeparator(text) });
    } else {
      wb = XLSX.read(new Uint8Array(data), { ...common, type: 'array', cellDates: true, dense: true });
    }
  } catch {
    throw new ReadError('import.read.corrupt');
  }
  const sheets = wb.SheetNames.flatMap((name) => {
    const ws = wb.Sheets[name];
    return ws ? [toGrid(XLSX, name.normalize('NFC'), ws)] : [];
  });
  if (!sheets.some((s) => s.rows.some((r) => r.some((c) => c !== ''))))
    throw new ReadError('import.read.empty');
  return { sheets, sha256: hash };
}
