/**
 * Checks shared by the tests of the exported files: what Excel and
 * PowerPoint refuse to open (ECMA-376 element order, characters that XML
 * 1.0 forbids). Used by tests only.
 */
import * as XLSX from 'xlsx';

/** Children of a worksheet, in the order of ECMA-376 §18.3.1.99. */
export const SCHEMA = [
  'sheetPr',
  'dimension',
  'sheetViews',
  'sheetFormatPr',
  'cols',
  'sheetData',
  'sheetCalcPr',
  'sheetProtection',
  'protectedRanges',
  'scenarios',
  'autoFilter',
  'sortState',
  'dataConsolidate',
  'customSheetViews',
  'mergeCells',
  'phoneticPr',
  'conditionalFormatting',
  'dataValidations',
  'hyperlinks',
  'printOptions',
  'pageMargins',
  'pageSetup',
  'headerFooter',
  'rowBreaks',
  'colBreaks',
  'customProperties',
  'cellWatches',
  'ignoredErrors',
  'smartTags',
  'drawing',
  'legacyDrawing',
  'legacyDrawingHF',
  'drawingHF',
  'picture',
  'oleObjects',
  'controls',
  'webPublishItems',
  'tableParts',
  'extLst',
];
/** Names of the direct children of the root element. */
export function topLevel(xml: string): string[] {
  const body = xml.slice(xml.indexOf('>', xml.indexOf('<worksheet')) + 1, xml.lastIndexOf('</worksheet>'));
  const names: string[] = [];
  let depth = 0;
  for (const m of body.matchAll(/<(\/?)([A-Za-z]+)[^>]*?(\/?)>/g)) {
    if (m[1]) depth -= 1;
    else {
      if (depth === 0) names.push(m[2] ?? '');
      if (!m[3]) depth += 1;
    }
  }
  return names;
}

/** Worksheet children that break the order of §18.3.1.99 (empty: valid). */
export function misplaced(xml: string): string[] {
  const parts = topLevel(xml);
  const rank = parts.map((t) => SCHEMA.indexOf(t));
  return parts.filter((_, i) => rank[i] === -1 || (i > 0 && (rank[i] ?? 0) < (rank[i - 1] ?? 0)));
}

/** Characters that XML 1.0 forbids, which make Office refuse the file. */
// eslint-disable-next-line no-control-regex
export const FORBIDDEN_XML = /[\u0000-\u0008\u000B\u000C\u000E-\u001F\uFFFE\uFFFF]/;

/** XML parts of an Office package, by path. */
export function xmlParts(bytes: Uint8Array): Map<string, string> {
  const zip = XLSX.CFB.read(bytes, { type: 'array' });
  const dec = new TextDecoder();
  const out = new Map<string, string>();
  zip.FullPaths.forEach((path: string, i: number) => {
    const content = zip.FileIndex[i]?.content;
    if (/\.(xml|rels)$/.test(path) && content) out.set(path, dec.decode(content as Uint8Array));
  });
  return out;
}
