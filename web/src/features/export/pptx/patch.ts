import { DOWN } from './palette';
import { conformChart, conformPresentation, conformText } from './schema';

/** Number format of the decrease labels of a cascade: always in parentheses. */
function downFormat(code: string): string {
  const positive = code.split(';')[0] ?? code;
  return `(${positive});(${positive});;`;
}

/**
 * Touches up one chart part written by pptxgenjs, which has no per-series
 * label options:
 * - the invisible base of a cascade (`noFill`) carries no label;
 * - its decrease series shows values in parentheses;
 * - empty points are left out instead of written as `<c:v></c:v>`, which
 *   is not a number and makes PowerPoint repair the file.
 */
export function patchChartXml(xml: string): string {
  const series = xml.replace(/<c:ser>[\s\S]*?<\/c:ser>/g, (ser) => {
    const fill = /<c:spPr>([\s\S]*?)<\/c:spPr>/.exec(ser)?.[1] ?? '';
    if (fill.includes('<a:noFill/>'))
      return ser.replace(/<c:dLbls>[\s\S]*?<\/c:dLbls>/, '<c:dLbls><c:delete val="1"/></c:dLbls>');
    if (fill.includes(`val="${DOWN}"`))
      return ser.replace(
        /(<c:dLbls><c:numFmt formatCode=")([^"]*)(")/,
        (_, open: string, code: string, close: string) => `${open}${downFormat(code)}${close}`,
      );
    return ser;
  });
  return series.replace(/<c:pt idx="\d+"><c:v><\/c:v><\/c:pt>/g, '');
}

/**
 * Applies {@link patchChartXml} to every chart of a .pptx file, then brings
 * every part in line with the schemas PowerPoint checks ({@link conformChart}).
 */
export async function patchCharts(bytes: Uint8Array): Promise<Uint8Array> {
  const { default: JSZip } = await import('jszip');
  const zip = await JSZip.loadAsync(bytes);
  for (const name of Object.keys(zip.files).filter((n) => n.endsWith('.xml') || n.endsWith('.rels'))) {
    const file = zip.file(name);
    if (!file) continue;
    const xml = await file.async('string');
    zip.file(
      name,
      /^ppt\/charts\/chart\d+\.xml$/.test(name)
        ? conformChart(patchChartXml(xml))
        : name === 'ppt/presentation.xml'
          ? conformPresentation(conformText(xml))
          : conformText(xml),
    );
  }
  return zip.generateAsync({ type: 'uint8array', compression: 'DEFLATE' });
}
