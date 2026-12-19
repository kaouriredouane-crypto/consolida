/**
 * Cell styles of the exported workbooks. SheetJS Community writes values,
 * number formats, merges and links but no fonts, fills or borders: the
 * writer gives every cell a style from this registry, and the stylesheet
 * built here replaces the one SheetJS wrote (see `package.ts`).
 */

export const TITLE_FONT = 'Georgia';
export const BODY_FONT = 'Arial';

/** Ink colours (light « Éditorial de cabinet » theme), without `#`. */
export const INK = '18160F';
export const TEXT_2 = '48433A';
export const TEXT_3 = '6B6457';
export const RULE = 'D9CFBD';
export const SURFACE = 'F4EFE6';
export const WHITE = 'FFFFFF';
/** Variances (DESIGN §2.1): favourable and unfavourable, as on the screen. */
export const POSITIVE = '2A6139';
export const NEGATIVE = 'A8321D';
/** Amounts a reader may change (« Hypothèses »): blue ink on a light fill. */
export const INPUT_INK = '1F3A9C';
export const INPUT_FILL = 'FBF6E3';

/** Differential styles of the conditional formats: 0 unfavourable, 1 favourable. */
export const DXF = { negative: 0, positive: 1 } as const;

/** Number formats: thousands separated, negatives in parentheses, zero as a dash. */
export const FORMATS = {
  money: '#,##0;(#,##0);"–"',
  bps: '0.0%;(0.0%);"–"',
  qty: '#,##0.00;(#,##0.00);"–"',
  qtyWhole: '#,##0;(#,##0);"–"',
  int: '0',
  /** Data workbooks: amounts to the cent, ratios to the hundredth of a point. */
  money2: '#,##0.00;(#,##0.00);"–"',
  ratio: '0.00%;(0.00%);"–"',
} as const;
export type FormatName = keyof typeof FORMATS;

export interface Font {
  name?: string;
  size?: number;
  bold?: boolean;
  italic?: boolean;
  underline?: boolean;
  color?: string;
}

export type Edge = { style: 'hair' | 'thin' | 'medium'; color: string } | null;

export interface Style {
  font?: Font;
  fill?: string;
  border?: { top?: Edge; bottom?: Edge };
  format?: FormatName;
  align?: 'left' | 'right' | 'center';
  valign?: 'top' | 'center' | 'bottom';
  wrap?: boolean;
  indent?: number;
}

const esc = (s: string) =>
  s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');

/** Deduplicated styles; index 0 is the default style of every other cell. */
export class StyleBook {
  private readonly styles: Style[] = [{}];
  private readonly index = new Map<string, number>([['{}', 0]]);

  /** Index (`s` attribute) of a style, added on first use. */
  id(style: Style): number {
    const key = JSON.stringify(style);
    const known = this.index.get(key);
    if (known !== undefined) return known;
    this.styles.push(style);
    this.index.set(key, this.styles.length - 1);
    return this.styles.length - 1;
  }

  /** `xl/styles.xml` with the fonts, fills, borders and formats used. */
  xml(): string {
    const fonts: string[] = [];
    const fills = [
      '<fill><patternFill patternType="none"/></fill>',
      '<fill><patternFill patternType="gray125"/></fill>',
    ];
    const borders: string[] = ['<border><left/><right/><top/><bottom/><diagonal/></border>'];
    const formats = [...new Set(Object.values(FORMATS))];
    const pick = (list: string[], xml: string) => {
      const i = list.indexOf(xml);
      if (i >= 0) return i;
      list.push(xml);
      return list.length - 1;
    };
    const xfs = this.styles.map((s) => {
      const f = s.font ?? {};
      const font = pick(
        fonts,
        `<font>${f.bold ? '<b/>' : ''}${f.italic ? '<i/>' : ''}${f.underline ? '<u/>' : ''}<sz val="${f.size ?? 10}"/><color rgb="FF${f.color ?? INK}"/><name val="${esc(f.name ?? BODY_FONT)}"/><family val="${f.name === TITLE_FONT ? 1 : 2}"/></font>`,
      );
      const fill = s.fill
        ? pick(
            fills,
            `<fill><patternFill patternType="solid"><fgColor rgb="FF${s.fill}"/><bgColor indexed="64"/></patternFill></fill>`,
          )
        : 0;
      const edge = (name: string, e: Edge | undefined) =>
        e ? `<${name} style="${e.style}"><color rgb="FF${e.color}"/></${name}>` : `<${name}/>`;
      const border = s.border
        ? pick(
            borders,
            `<border><left/><right/>${edge('top', s.border.top)}${edge('bottom', s.border.bottom)}<diagonal/></border>`,
          )
        : 0;
      const numFmt = s.format ? 164 + formats.indexOf(FORMATS[s.format]) : 0;
      const align =
        s.align || s.valign || s.wrap || s.indent
          ? `<alignment${s.align ? ` horizontal="${s.align}"` : ''} vertical="${s.valign ?? 'center'}"${s.wrap ? ' wrapText="1"' : ''}${s.indent ? ` indent="${s.indent}"` : ''}/>`
          : '';
      const flags = [
        numFmt ? ' applyNumberFormat="1"' : '',
        ' applyFont="1"',
        fill ? ' applyFill="1"' : '',
        border ? ' applyBorder="1"' : '',
        align ? ' applyAlignment="1"' : '',
      ].join('');
      return `<xf numFmtId="${numFmt}" fontId="${font}" fillId="${fill}" borderId="${border}" xfId="0"${flags}>${align}</xf>`;
    });
    return [
      '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>',
      '<styleSheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main">',
      `<numFmts count="${formats.length}">${formats.map((f, i) => `<numFmt numFmtId="${164 + i}" formatCode="${esc(f)}"/>`).join('')}</numFmts>`,
      `<fonts count="${fonts.length}">${fonts.join('')}</fonts>`,
      `<fills count="${fills.length}">${fills.join('')}</fills>`,
      `<borders count="${borders.length}">${borders.join('')}</borders>`,
      '<cellStyleXfs count="1"><xf numFmtId="0" fontId="0" fillId="0" borderId="0"/></cellStyleXfs>',
      `<cellXfs count="${xfs.length}">${xfs.join('')}</cellXfs>`,
      '<cellStyles count="1"><cellStyle name="Normal" xfId="0" builtinId="0"/></cellStyles>',
      `<dxfs count="2"><dxf><font><color rgb="FF${NEGATIVE}"/></font></dxf><dxf><font><color rgb="FF${POSITIVE}"/></font></dxf></dxfs>`,
      '<tableStyles count="0" defaultTableStyle="TableStyleMedium9" defaultPivotStyle="PivotStyleLight16"/>',
      '</styleSheet>',
    ].join('');
  }
}

/**
 * Styles of the workbook in the holding colour: the accent fills the table
 * headers and colours the brand line, the links and the tab.
 */
export function palette(accent: string) {
  const body = (o: Font = {}): Font => ({ name: BODY_FONT, size: 10, color: INK, ...o });
  const hair: Edge = { style: 'hair', color: RULE };
  const strong: Edge = { style: 'thin', color: INK };
  const named = {
    brand: { font: body({ size: 9, bold: true, color: accent }) },
    coverTitle: { font: { name: TITLE_FONT, size: 26, color: INK }, valign: 'top', wrap: true },
    title: { font: { name: TITLE_FONT, size: 16, bold: true, color: INK }, valign: 'top', wrap: true },
    subtitle: { font: body({ size: 10, italic: true, color: TEXT_2 }), valign: 'top', wrap: true },
    note: { font: body({ size: 8, italic: true, color: TEXT_3 }) },
    noteRight: { font: body({ size: 8, italic: true, color: TEXT_3 }), align: 'right' },
    link: { font: body({ size: 9, underline: true, color: accent }), align: 'right' },
    tocLink: { font: body({ size: 10, underline: true, color: accent }) },
    rule: { border: { bottom: { style: 'medium', color: accent } } },
    section: {
      font: body({ size: 9, bold: true, color: accent }),
      border: { bottom: { style: 'thin', color: accent } },
    },
    metaLabel: { font: body({ size: 9, color: TEXT_3 }) },
    metaValue: { font: body({ size: 10 }) },
    confidential: { font: body({ size: 8, bold: true, color: TEXT_3 }) },
  } satisfies Record<string, Style>;
  return {
    ...(named as Record<keyof typeof named, Style>),
    head: (right: boolean): Style => ({
      font: body({ size: 9, bold: true, color: WHITE }),
      fill: accent,
      align: right ? 'right' : 'left',
      valign: 'center',
      wrap: true,
      indent: right ? 0 : 1,
    }),
    /** An amount the reader may change (« Hypothèses » sheet). */
    input: (format: FormatName | undefined, last: boolean): Style => ({
      font: body({ color: INPUT_INK }),
      fill: INPUT_FILL,
      border: { top: null, bottom: last ? strong : hair },
      ...(format ? { format } : {}),
      align: 'right',
      valign: 'center',
    }),
    cell: (o: {
      format?: FormatName;
      bold: boolean;
      last: boolean;
      label: boolean;
      right: boolean;
    }): Style => ({
      font: body({ bold: o.bold }),
      ...(o.bold ? { fill: SURFACE } : {}),
      border: { top: o.bold ? strong : null, bottom: o.last ? strong : hair },
      ...(o.format ? { format: o.format } : {}),
      align: o.right ? 'right' : 'left',
      valign: 'center',
      ...(o.label ? { indent: 1 } : {}),
    }),
  };
}
