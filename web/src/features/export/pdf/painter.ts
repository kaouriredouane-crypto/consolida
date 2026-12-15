import type { PDFFont, PDFPage, RGB } from 'pdf-lib';

/** A4 landscape, in points. */
export const PAGE_W = 841.89;
export const PAGE_H = 595.28;
export const MARGIN = 40;

/** Fonts of the document, and pdf-lib's colour maker (pdf-lib is loaded only when exporting). */
export interface Fonts {
  regular: PDFFont;
  bold: PDFFont;
  rgb: (r: number, g: number, b: number) => RGB;
}

export interface TextStyle {
  size: number;
  color: string;
  bold?: boolean;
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

  font(bold?: boolean): PDFFont {
    return bold ? this.fonts.bold : this.fonts.regular;
  }

  width(text: string, style: TextStyle): number {
    const font = this.font(style.bold);
    return font.widthOfTextAtSize(drawable(text, font), style.size);
  }

  /** One line of text whose top is at `y`, shortened with « … » to fit `w`. */
  text(text: string, x: number, y: number, w: number, style: TextStyle) {
    const line = this.fit(text, w, style);
    const tw = this.width(line, style);
    const left = style.align === 'right' ? x + w - tw : style.align === 'center' ? x + (w - tw) / 2 : x;
    this.page.drawText(drawable(line, this.font(style.bold)), {
      x: left,
      y: PAGE_H - y - style.size * 0.8,
      size: style.size,
      font: this.font(style.bold),
      color: this.color(style.color),
    });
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

  circle(x: number, y: number, r: number, fill: string) {
    this.page.drawCircle({ x, y: PAGE_H - y, size: r, color: this.color(fill) });
  }
}
