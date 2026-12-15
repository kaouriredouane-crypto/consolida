/**
 * Brings the parts pptxgenjs writes in line with the PresentationML and
 * DrawingML schemas (ECMA-376), which PowerPoint checks when it opens a
 * file: elements in the order of their sequence, no element a chart type
 * does not allow.
 */

/** Characters XML 1.0 forbids; a label imported with one breaks the part. */
// eslint-disable-next-line no-control-regex
const FORBIDDEN = /[\u0000-\u0008\u000B\u000C\u000E-\u001F\uFFFE\uFFFF]/g;

/** Children of `c:ser` in a bar chart, in schema order (§21.2.2.170). */
const BAR_SER = [
  'idx',
  'order',
  'tx',
  'spPr',
  'invertIfNegative',
  'pictureOptions',
  'dPt',
  'dLbls',
  'trendline',
  'errBars',
  'cat',
  'val',
  'shape',
  'extLst',
];
/** Children of `c:ser` in a line chart (§21.2.2.171): no `invertIfNegative`. */
const LINE_SER = [
  'idx',
  'order',
  'tx',
  'spPr',
  'marker',
  'dPt',
  'dLbls',
  'trendline',
  'errBars',
  'cat',
  'val',
  'smooth',
  'extLst',
];

/** Direct children of an element body, each with its name. */
function children(body: string): { name: string; xml: string }[] {
  const out: { name: string; xml: string }[] = [];
  const tag = /<(\/?)c:([A-Za-z]+)[^>]*?(\/?)>/g;
  let depth = 0;
  let start = 0;
  let name = '';
  for (let m = tag.exec(body); m; m = tag.exec(body)) {
    if (m[1]) {
      depth -= 1;
      if (depth === 0) out.push({ name, xml: body.slice(start, m.index + m[0].length) });
    } else {
      if (depth === 0) {
        start = m.index;
        name = m[2] ?? '';
      }
      if (m[3]) {
        if (depth === 0) out.push({ name, xml: m[0] });
      } else depth += 1;
    }
  }
  return out;
}

/** Keeps the children an element allows, in the order of its sequence. */
function reorder(body: string, sequence: string[]): string {
  const kids = children(body).filter((k) => sequence.includes(k.name));
  return kids
    .map((k, i) => ({ k, i }))
    .sort((a, b) => sequence.indexOf(a.k.name) - sequence.indexOf(b.k.name) || a.i - b.i)
    .map(({ k }) => k.xml)
    .join('');
}

/** A 2D bar or line chart: its series in order, two axes, a grouping first. */
function conformPlot(xml: string, kind: 'bar' | 'line'): string {
  return xml.replace(new RegExp(`<c:${kind}Chart>([\\s\\S]*?)</c:${kind}Chart>`, 'g'), (_m, body: string) => {
    const seq = kind === 'bar' ? BAR_SER : LINE_SER;
    let inner = body.replace(
      /<c:ser>([\s\S]*?)<\/c:ser>/g,
      (_s, ser: string) => `<c:ser>${reorder(ser, seq)}</c:ser>`,
    );
    // A 2D chart references exactly two axes (§21.2.2.16, §21.2.2.97).
    let axes = 0;
    inner = inner.replace(/<c:axId val="\d+"\/>/g, (a) => (++axes <= 2 ? a : ''));
    if (kind === 'line' && !inner.includes('<c:grouping')) inner = `<c:grouping val="standard"/>${inner}`;
    return `<c:${kind}Chart>${inner}</c:${kind}Chart>`;
  });
}

/** One chart part, conformant. */
export function conformChart(xml: string): string {
  return conformPlot(conformPlot(xml.replace(FORBIDDEN, ''), 'bar'), 'line');
}

/** The presentation part: the notes master list follows the slide masters (§19.2.1.26). */
export function conformPresentation(xml: string): string {
  const notes = /<p:notesMasterIdLst>[\s\S]*?<\/p:notesMasterIdLst>/.exec(xml)?.[0];
  if (!notes) return xml;
  return xml.replace(notes, '').replace(/(<\/p:sldMasterIdLst>)/, `$1${notes}`);
}

/** Any other XML part: without the characters XML forbids. */
export const conformText = (xml: string) => xml.replace(FORBIDDEN, '');
