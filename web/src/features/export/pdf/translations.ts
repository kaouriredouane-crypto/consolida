import type { Unit } from '@/lib/format';

type Translate = (key: string, values?: Record<string, string>) => string;

const UNITS: Unit[] = ['MAD', 'kMAD', 'MMAD'];
/** The texts of the report, with the names of their values. */
const KEYS: [string, string[]][] = [
  ['export.cover.masked', []],
  ['export.cover.author', []],
  ['export.cover.date', []],
  ['export.cover.currency', []],
  ['export.pdf.scope', []],
  ['export.pdf.period', []],
  ['export.pdf.versions', []],
  ['export.pdf.contents', []],
  ['export.pdf.notes', []],
  ['export.pdf.page', ['n', 'total']],
  ['export.pdf.figure', ['n']],
  ['export.unitNote', ['unit']],
  ['export.continued', []],
  ...UNITS.map((u): [string, string[]] => [`units.${u}`, []]),
];

const slot = (name: string) => `⟦${name}⟧`;

/**
 * The report's texts in the user's language, values left as slots: the
 * PDF is written in a worker, which has no i18next.
 */
export function pdfDictionary(tr: Translate): Record<string, string> {
  return Object.fromEntries(
    KEYS.map(([key, names]) => [key, tr(key, Object.fromEntries(names.map((n) => [n, slot(n)])))]),
  );
}

/** Translation function over a dictionary made by `pdfDictionary`. */
export function fromDictionary(dict: Record<string, string>): Translate {
  return (key, values = {}) =>
    Object.entries(values).reduce((text, [n, v]) => text.split(slot(n)).join(v), dict[key] ?? key);
}
