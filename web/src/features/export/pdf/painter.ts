import type { PDFDocument, PDFFont, PDFPage, RGB } from 'pdf-lib';
import { PAPER } from '../pptx/palette';

/** A4 landscape, in points. */
export const PAGE_W = 841.89;
export const PAGE_H = 595.28;
export const MARGIN = 40;

/** Fonts of the document, and pdf-lib's colour maker (pdf-lib is loaded only when exporting). */
export interface Fonts {
  regular: PDFFont;
  bold: PDFFont;
  /** Serif of the message titles (Source Serif 4 semibold, DESIGN §3). */
  title: PDFFont;
  rgb: (r: number, g: number, b: number) => RGB;
}

export interface TextStyle {
  size: number;
  color: string;
  bold?: boolean;
  /** Title serif (Source Serif 4) instead of Inter. */
  serif?: boolean;
  /** Extra space between letters, in points (kickers in capitals). */
  tracking?: number;
  align?: 'left' | 'right' | 'center';
}

/** Stand-ins for characters the embedded Inter (latin) does not have. */
const STAND_INS: Record<string, string> = {
  '\u202f': '\u2009', // narrow no-break space (French figures) → thin space
  '\u2011': '-', // non-breaking hyphen
  '\u2192': '\u203a', // → (versions compared)
};
const charsets = new WeakMap<PDFFont, Set<number>>();

/** The text with only characters the font can draw (others replaced or dropped). */
export function drawable(text: string, font: PDFFont): string {
  let set = charsets.get(font);
  if (!set) {
    set = new Set(font.getCharacterSet());
    charsets.set(font, set);
  }
  let out = '';
  for (const ch of text) {
    const c = set.has(ch.codePointAt(0) ?? 0) ? ch : (STAND_INS[ch] ?? (/\s/.test(ch) ? ' ' : ''));
    out += c;
  }
  return out;
}

/**
 * Drawing on one page with the origin at the top left, as a layout reads
 * (pdf-lib counts from the bottom left).
 */
export class Painter {
  constructor(
    readonly page: PDFPage,
    readonly fonts: Fonts,
  ) {}

  /** `0B1220` → pdf-lib colour. */
  color(hex: string): RGB {
    const n = parseInt(hex, 16);
    return this.fonts.rgb(((n >> 16) & 255) / 255, ((n >> 8) & 255) / 255, (n & 255) / 255);
  }

  font(style: Pick<TextStyle, 'bold' | 'serif'>): PDFFont {
    if (style.serif) return this.fonts.title;
    return style.bold ? this.fonts.bold : this.fonts.regular;
  }

  width(text: string, style: TextStyle): number {
    const font = this.font(style);
    const t = drawable(text, font);
    return font.widthOfTextAtSize(t, style.size) + (style.tracking ?? 0) * [...t].length;
  }

  /** One line of text whose top is at `y`, shortened with « … » to fit `w`. */
  text(text: string, x: number, y: number, w: number, style: TextStyle) {
    const line = this.fit(text, w, style);
    const tw = this.width(line, style);
    const left = style.align === 'right' ? x + w - tw : style.align === 'center' ? x + (w - tw) / 2 : x;
    const font = this.font(style);
    const options = { size: style.size, font, color: this.color(style.color) };
    const base = PAGE_H - y - style.size * 0.8;
    const t = drawable(line, font);
    if (!style.tracking) {
      this.page.drawText(t, { ...options, x: left, y: base });
      return;
    }
    // Letter-spaced capitals: one glyph at a time (pdf-lib has no Tc operator).
    let at = left;
    for (const ch of t) {
      this.page.drawText(ch, { ...options, x: at, y: base });
      at += font.widthOfTextAtSize(ch, style.size) + style.tracking;
    }
  }

  fit(text: string, w: number, style: TextStyle): string {
    if (this.width(text, style) <= w) return text;
    // Longest prefix that fits with « … », by bisection: a long label
    // (an imported text without spaces) stays quick to shorten.
    let lo = 1;
    let hi = text.length - 1;
    while (lo < hi) {
      const mid = Math.ceil((lo + hi) / 2);
      if (this.width(`${text.slice(0, mid)}…`, style) <= w) lo = mid;
      else hi = mid - 1;
    }
    return `${text.slice(0, lo).trimEnd()}…`;
  }

  /** Words laid out on lines of at most `w` points (at most `max` lines). */
  wrap(text: string, w: number, style: TextStyle, max = Infinity): string[] {
    const lines: string[] = [];
    for (const paragraph of text.split('\n')) {
      let line = '';
      for (const word of paragraph.split(/\s+/).filter(Boolean)) {
        const next = line ? `${line} ${word}` : word;
        if (line && this.width(next, style) > w) {
          lines.push(line);
          line = word;
        } else line = next;
      }
      lines.push(line);
    }
    if (lines.length <= max) return lines;
    const kept = lines.slice(0, max);
    kept[max - 1] = this.fit(`${kept[max - 1] ?? ''}…`, w, style);
    return kept;
  }

  /** Wrapped text; returns the height used. */
  paragraph(
    text: string,
    x: number,
    y: number,
    w: number,
    style: TextStyle,
    lineHeight = 1.3,
    max = Infinity,
  ) {
    const lines = this.wrap(text, w, style, max);
    lines.forEach((l, i) => this.text(l, x, y + i * style.size * lineHeight, w, style));
    return lines.length * style.size * lineHeight;
  }

  rect(x: number, y: number, w: number, h: number, fill: string) {
    if (w <= 0 || h <= 0) return;
    this.page.drawRectangle({ x, y: PAGE_H - y - h, width: w, height: h, color: this.color(fill) });
  }

  line(x1: number, y1: number, x2: number, y2: number, stroke: string, thickness = 0.5) {
    this.page.drawLine({
      start: { x: x1, y: PAGE_H - y1 },
      end: { x: x2, y: PAGE_H - y2 },
      thickness,
      color: this.color(stroke),
    });
  }

  /** Filled SVG path in page coordinates (top left origin), with an opacity. */
  path(d: string, fill: string, opacity = 1) {
    this.page.drawSvgPath(d, { x: 0, y: PAGE_H, color: this.color(fill), opacity, borderWidth: 0 });
  }

  circle(x: number, y: number, r: number, fill: string) {
    this.page.drawCircle({ x, y: PAGE_H - y, size: r, color: this.color(fill) });
  }
}

/** A new page on the paper of the application (inserted at `at` if given). */
export function paperPage(doc: PDFDocument, fonts: Fonts, at?: number): Painter {
  const size: [number, number] = [PAGE_W, PAGE_H];
  const page = at === undefined ? doc.addPage(size) : doc.insertPage(at, size);
  const p = new Painter(page, fonts);
  p.rect(0, 0, PAGE_W, PAGE_H, PAPER);
  return p;
}

/** Kicker of the « Éditorial de cabinet » style: small letter-spaced capitals. */
export const kicker = (color: string, align: TextStyle['align'] = 'left'): TextStyle => ({
  size: 7,
  color,
  bold: true,
  tracking: 0.9,
  align,
});
