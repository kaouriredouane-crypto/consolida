import type { PDFDocument, PDFImage, PDFPage } from 'pdf-lib';
import type { ExportContext } from '@/backend/generated/ExportContext';
import type { XPage } from '../document';
import { BORDER, INK, KICKER, TEXT_2, TEXT_3 } from '../pptx/palette';
import type { PdfExtras } from '../write-pdf';
import { MARGIN, PAGE_H, PAGE_W, Painter, kicker, paperPage, type Fonts } from './painter';

type Translate = (key: string, values?: Record<string, string>) => string;

const W = PAGE_W - 2 * MARGIN;
const BOTTOM = 528;

/** A line of the contents. */
export interface Entry {
  title: string;
  group: string;
  page: number;
}

function date(ctx: ExportContext): string {
  return ctx.generatedAt.slice(0, 10).split('-').reverse().join('/');
}

/** Cover (EX-E01): logo, title, scope, period, versions, author, date. */
export function cover(
  doc: PDFDocument,
  fonts: Fonts,
  pages: XPage[],
  ctx: ExportContext,
  extras: PdfExtras,
  logo: PDFImage | null,
  tr: Translate,
) {
  const p = paperPage(doc, fonts);
  if (logo) {
    const s = logo.scaleToFit(90, 60);
    p.page.drawImage(logo, { x: 70, y: PAGE_H - 70 - s.height, width: s.width, height: s.height });
  }
  p.text(ctx.holdingName.toUpperCase(), 70, 170, PAGE_W - 140, { ...kicker(KICKER), size: 9, tracking: 1.4 });
  const used = p.paragraph(
    pages.map((pg) => pg.title).join(' · '),
    70,
    192,
    PAGE_W - 140,
    { size: 32, color: INK, serif: true },
    1.12,
    3,
  );
  const rows: [string, string][] = [];
  if (extras.cover) {
    rows.push([tr('export.pdf.scope'), extras.cover.scope]);
    rows.push([tr('export.pdf.period'), extras.cover.period]);
    rows.push([tr('export.pdf.versions'), extras.cover.versions]);
  }
  rows.push(
    [tr('export.cover.author'), ctx.author],
    [tr('export.cover.date'), date(ctx)],
    [tr('export.cover.currency'), ctx.currency],
  );
  let y = 192 + used + 40;
  p.line(70, y - 14, PAGE_W - 70, y - 14, INK, 1.2);
  for (const [k, v] of rows) {
    p.text(k.toUpperCase(), 70, y + 1, 150, { ...kicker(TEXT_3), size: 6.5 });
    p.text(v, 230, y, PAGE_W - 300, { size: 9, color: INK });
    p.line(70, y + 13, PAGE_W - 70, y + 13, BORDER, 0.3);
    y += 18;
  }
  if (ctx.maskNames) p.text(tr('export.cover.masked'), 70, y + 8, PAGE_W - 140, { size: 8, color: TEXT_3 });
}

export function contents(doc: PDFDocument, fonts: Fonts, entries: Entry[], tr: Translate) {
  const p = paperPage(doc, fonts, 1);
  p.text(tr('export.pdf.contents'), MARGIN, 40, W, { size: 20, color: INK, serif: true });
  p.line(MARGIN, 68, MARGIN + W, 68, INK, 1.2);
  let y = 84;
  let group = '';
  for (const e of entries) {
    if (y > BOTTOM) break;
    if (e.group !== group) {
      group = e.group;
      y += 6;
      p.text(group.toUpperCase(), MARGIN, y, W, kicker(KICKER));
      y += 14;
    }
    p.text(e.title, MARGIN + 10, y, W - 60, { size: 9.5, color: INK });
    p.text(String(e.page), MARGIN, y, W, { size: 9.5, color: TEXT_2, align: 'right' });
    p.line(MARGIN + 10, y + 13, MARGIN + W, y + 13, BORDER, 0.3);
    y += 18;
  }
}

/** Footer of every page but the cover: holding, logo, page number. */
export function footers(
  doc: PDFDocument,
  fonts: Fonts,
  ctx: ExportContext,
  logo: PDFImage | null,
  tr: Translate,
) {
  const all = doc.getPages();
  all.forEach((page: PDFPage, i) => {
    if (i === 0) return;
    const p = new Painter(page, fonts);
    p.line(MARGIN, 552, PAGE_W - MARGIN, 552, BORDER, 0.5);
    let x = MARGIN;
    if (logo) {
      const s = logo.scaleToFit(28, 14);
      page.drawImage(logo, { x, y: PAGE_H - 572, width: s.width, height: s.height });
      x += s.width + 8;
    }
    p.text(ctx.holdingName, x, 560, 300, { size: 7, color: TEXT_3 });
    p.text(tr('export.pdf.page', { n: String(i + 1), total: String(all.length) }), MARGIN, 560, W, {
      size: 7,
      color: TEXT_3,
      align: 'right',
    });
  });
}
