import type { PDFDocument, PDFImage, PDFPage } from 'pdf-lib';
import type { ExportContext } from '@/backend/generated/ExportContext';
import type { XPage } from '../document';
import { BORDER, INK, TEXT_2, TEXT_3 } from '../pptx/palette';
import type { PdfExtras } from '../write-pdf';
import { MARGIN, PAGE_H, PAGE_W, Painter, type Fonts } from './painter';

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
  accent: string,
  logo: PDFImage | null,
  tr: Translate,
) {
  const p = new Painter(doc.addPage([PAGE_W, PAGE_H]), fonts);
  p.rect(0, 0, 10, PAGE_H, accent);
  if (logo) {
    const s = logo.scaleToFit(90, 60);
    p.page.drawImage(logo, { x: 70, y: PAGE_H - 70 - s.height, width: s.width, height: s.height });
  }
  p.text(ctx.holdingName, 70, 170, PAGE_W - 140, { size: 13, color: TEXT_2 });
  const used = p.paragraph(
    pages.map((pg) => pg.title).join(' · '),
    70,
    192,
    PAGE_W - 140,
    { size: 30, color: INK, bold: true },
    1.15,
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
  p.line(70, y - 14, PAGE_W - 70, y - 14, BORDER, 0.5);
  for (const [k, v] of rows) {
    p.text(k, 70, y, 150, { size: 9, color: TEXT_3 });
    p.text(v, 230, y, PAGE_W - 300, { size: 9, color: INK });
    y += 17;
  }
  if (ctx.maskNames) p.text(tr('export.cover.masked'), 70, y + 8, PAGE_W - 140, { size: 8, color: TEXT_3 });
}

export function contents(doc: PDFDocument, fonts: Fonts, entries: Entry[], accent: string, tr: Translate) {
  const p = new Painter(doc.insertPage(1, [PAGE_W, PAGE_H]), fonts);
  p.rect(MARGIN, 42, 3, 22, accent);
  p.text(tr('export.pdf.contents'), MARGIN + 12, 44, W, { size: 15, color: INK, bold: true });
  let y = 96;
  let group = '';
  for (const e of entries) {
    if (y > BOTTOM) break;
    if (e.group !== group) {
      group = e.group;
      y += 6;
      p.text(group.toUpperCase(), MARGIN, y, W, { size: 7, color: TEXT_3, bold: true });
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
