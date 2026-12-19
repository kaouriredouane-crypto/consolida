/**
 * Touches up the package that SheetJS Community wrote: it has no cell
 * styles, frozen panes, page setup, header and footer or tab colour, so
 * they are added to the XML of each sheet, and the stylesheet is replaced
 * by the one of the {@link StyleBook}.
 */
import { DXF, type StyleBook } from './styles';

type Cfb = typeof import('xlsx').CFB;

/** What is added to one sheet. */
export interface SheetFinish {
  /** Style index per cell reference (`B7` → 12); other cells keep style 0. */
  styles: Map<string, number>;
  /** Frozen columns and rows (0 and 0: nothing frozen). */
  freeze: { x: number; y: number };
  /** Tab colour, without `#`. */
  tab?: string;
  /** Page footer (`&L…&C…&R…`). */
  footer: string;
  /** Ranges of variance cells coloured by sign (`E7:E40 F7:F40`). */
  toned?: string;
}

/** Worksheet parts that follow the conditional formats (§18.3.1.99). */
const AFTER_CF =
  /<(dataValidations|hyperlinks|printOptions|pageMargins|pageSetup|headerFooter|rowBreaks|colBreaks|customProperties|cellWatches|ignoredErrors|smartTags|drawing|legacyDrawing|legacyDrawingHF|drawingHF|picture|oleObjects|controls|webPublishItems|tableParts|extLst)[\s>/]/;

/** Variances in green when favourable (≥ 0 for the core), in red below. */
function tonedXml(sqref: string): string {
  const rule = (dxf: number, priority: number, op: string) =>
    `<cfRule type="cellIs" dxfId="${dxf}" priority="${priority}" operator="${op}"><formula>0</formula></cfRule>`;
  return `<conditionalFormatting sqref="${sqref}">${rule(DXF.negative, 1, 'lessThan')}${rule(DXF.positive, 2, 'greaterThan')}</conditionalFormatting>`;
}

const COL = (c: number) => {
  let s = '';
  for (let n = c + 1; n > 0; n = Math.floor((n - 1) / 26)) s = String.fromCharCode(65 + ((n - 1) % 26)) + s;
  return s;
};
export const cellRef = (r: number, c: number) => `${COL(c)}${r + 1}`;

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

/** Worksheet parts that follow the header and footer (§18.3.1.99). */
const AFTER_FOOTER =
  /<(rowBreaks|colBreaks|customProperties|cellWatches|ignoredErrors|smartTags|drawing|legacyDrawing|legacyDrawingHF|drawingHF|picture|oleObjects|controls|webPublishItems|tableParts|extLst)[\s>/]/;

/**
 * Text without what XML 1.0 forbids: control characters (imported labels
 * can carry them), the non-characters U+FFFE and U+FFFF, and unpaired
 * surrogates. Excel refuses a workbook that holds any of them.
 */
export const xmlSafe = (s: string) =>
  s
    // eslint-disable-next-line no-control-regex
    .replace(/[\u0000-\u0008\u000B\u000C\u000E-\u001F\uFFFE\uFFFF]/g, '')
    .replace(/[\uD800-\uDBFF](?![\uDC00-\uDFFF])|(?<![\uD800-\uDBFF])[\uDC00-\uDFFF]/g, '');

/**
 * Text for a header or footer section: `&` starts a code there
 * (`&S` strikes through, `&P` is the page), so a literal one is doubled.
 * A footer holds 255 characters at most: a section is kept short.
 */
export const footerText = (s: string) => {
  const t = xmlSafe(s).replace(/\s+/g, ' ').trim();
  return (t.length > 60 ? `${t.slice(0, 59)}…` : t).replace(/&/g, '&&');
};

const escapeXml = (s: string) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');

/** Applies {@link SheetFinish} to the XML of one worksheet. */
export function finishSheet(xml: string, f: SheetFinish): string {
  let out = xml.replace(
    /<c r="([A-Z]+\d+)"([^>]*?)(\/?)>/g,
    (_m, ref: string, attrs: string, close: string) => {
      const rest = attrs.replace(/\s+s="\d+"/, '');
      const s = f.styles.get(ref) ?? 0;
      return `<c r="${ref}"${s ? ` s="${s}"` : ''}${rest}${close}>`;
    },
  );
  // Sheet properties come first in a worksheet (§18.3.1.99).
  const pr = `<sheetPr>${f.tab ? `<tabColor rgb="FF${f.tab}"/>` : ''}<pageSetUpPr fitToPage="1"/></sheetPr>`;
  out = out.replace(/<sheetPr[^>]*\/>|<sheetPr[\s\S]*?<\/sheetPr>/, '');
  out = out.replace(/(<worksheet[^>]*>)/, `$1${pr}`);
  const pane = paneXml(f.freeze.x, f.freeze.y, ({ r, c }) => cellRef(r, c));
  const view = `<sheetViews><sheetView showGridLines="0" workbookViewId="0">${pane}</sheetView></sheetViews>`;
  out = /<sheetViews>[\s\S]*?<\/sheetViews>/.test(out)
    ? out.replace(/<sheetViews>[\s\S]*?<\/sheetViews>/, view)
    : out.replace(/(<dimension[^>]*\/>)/, `$1${view}`);
  const setup =
    '<pageSetup paperSize="9" orientation="landscape" fitToWidth="1" fitToHeight="0"/>' +
    `<headerFooter><oddFooter>${escapeXml(f.footer)}</oddFooter></headerFooter>`;
  const margins = '<pageMargins left="0.4" right="0.4" top="0.5" bottom="0.6" header="0.3" footer="0.3"/>';
  if (f.toned) {
    const next = AFTER_CF.exec(out);
    const at = next ? next.index : out.lastIndexOf('</worksheet>');
    out = `${out.slice(0, at)}${tonedXml(f.toned)}${out.slice(at)}`;
  }
  out = out.replace(/<pageMargins[^>]*\/>/, '').replace(/<pageSetup[^>]*\/>/, '');
  out = out.replace(/<headerFooter[\s\S]*?<\/headerFooter>|<headerFooter[^>]*\/>/, '');
  // Page margins, setup and footer follow the links, filter and merges and
  // come before the parts that close a worksheet, such as the ignored
  // errors SheetJS writes (§18.3.1.99): Excel refuses any other order.
  const after = AFTER_FOOTER.exec(out);
  const at = after ? after.index : out.lastIndexOf('</worksheet>');
  return `${out.slice(0, at)}${margins}${setup}${out.slice(at)}`;
}

/**
 * Rewrites the package: the stylesheet, then each sheet in order
 * (`sheet1.xml` is the first sheet of the workbook).
 */
export function finishPackage(
  CFB: Cfb,
  bytes: Uint8Array,
  book: StyleBook,
  sheets: SheetFinish[],
): Uint8Array {
  const zip = CFB.read(bytes, { type: 'array' });
  const enc = new TextEncoder();
  const dec = new TextDecoder();
  const put = (path: string, xml: string) => {
    const entry = CFB.find(zip, path);
    if (entry) entry.content = enc.encode(xml) as unknown as typeof entry.content;
    else CFB.utils.cfb_add(zip, path, enc.encode(xml));
  };
  put('/xl/styles.xml', book.xml());
  // Excel recomputes the formulas on opening (they give the cached values).
  const wbEntry = CFB.find(zip, '/xl/workbook.xml');
  if (wbEntry?.content) {
    const xml = dec.decode(wbEntry.content as Uint8Array).replace(/<calcPr[^>]*\/>/, '');
    const calc = '<calcPr calcId="191029" fullCalcOnLoad="1"/>';
    put(
      '/xl/workbook.xml',
      xml.includes('</definedNames>')
        ? xml.replace('</definedNames>', `</definedNames>${calc}`)
        : xml.replace('</sheets>', `</sheets>${calc}`),
    );
  }
  sheets.forEach((f, i) => {
    const entry = CFB.find(zip, `/xl/worksheets/sheet${i + 1}.xml`);
    if (!entry?.content) return;
    put(`/xl/worksheets/sheet${i + 1}.xml`, finishSheet(dec.decode(entry.content as Uint8Array), f));
  });
  const out = CFB.write(zip, { type: 'array', fileType: 'zip' }) as ArrayBuffer | number[];
  return out instanceof ArrayBuffer ? new Uint8Array(out) : Uint8Array.from(out);
}
