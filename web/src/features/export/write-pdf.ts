import { drawable } from './pptx/chart';
import type { PDFDocument, PDFImage } from 'pdf-lib';
import type { ExportContext } from '@/backend/generated/ExportContext';
import type { XPage, XSheet } from './document';
import { drawChart } from './pdf/chart';
import { MARGIN, PAGE_H, PAGE_W, Painter, kicker, paperPage, type Fonts } from './pdf/painter';
import { drawTable, paginate } from './pdf/table';
import { woffToSfnt } from './pdf/woff';
import { contents, cover, footers, type Entry } from './pdf/frame';
import { INK, KICKER, TEXT_2, TEXT_3, hex } from './pptx/palette';
import { moneyAmounts, tableUnitFor } from './pptx/units';

type Translate = (key: string, values?: Record<string, string>) => string;

/** Fonts as shipped (WOFF), converted for the PDF. */
export interface FontFiles {
  regular: Uint8Array;
  bold: Uint8Array;
  /** Source Serif 4 semibold, for the message titles. */
  title: Uint8Array;
}

/** What the report says about itself on its cover (EX-E01). */
export interface ReportCover {
  scope: string;
  period: string;
  versions: string;
}

export interface PdfExtras {
  cover?: ReportCover;
  /** Comments of the variances, as a table (last pages). */
  notes?: XSheet | null;
}

/** What the PDF worker receives: the report and its texts (pdf/translations.ts). */
export interface PdfJob {
  pages: XPage[];
  ctx: ExportContext;
  dict: Record<string, string>;
  extras: PdfExtras;
}

const W = PAGE_W - 2 * MARGIN;
const VISUAL_Y = 112;
const VISUAL_BOTTOM = 528;

/**
 * Header of a page, as the application shows a view: kicker (page title and
 * figure number), message title in the serif, ink rule, subtitle.
 */
function header(p: Painter, group: string, sheet: XSheet, fig: string, title: string) {
  p.text(group.toUpperCase(), MARGIN, 26, W - 80, kicker(KICKER));
  p.text(fig.toUpperCase(), MARGIN, 26, W, kicker(TEXT_3, 'right'));
  const h = p.paragraph(title, MARGIN, 40, W, { size: 16, color: INK, serif: true }, 1.15, 2);
  p.line(MARGIN, 44 + h, MARGIN + W, 44 + h, INK, 1.2);
  p.text(sheet.subtitle, MARGIN, 50 + h, W - 150, { size: 8.5, color: TEXT_2 });
}

function unitNote(p: Painter, text: string) {
  p.text(text, MARGIN, VISUAL_Y - 12, W, { size: 7, color: TEXT_3, align: 'right' });
}

function source(p: Painter, text: string, y: number) {
  p.paragraph(text, MARGIN, y + 6, W, { size: 7, color: TEXT_3 }, 1.25, 2);
}

/** Pages of one view: the chart page, or the table split over as many pages as needed. */
function sheetPages(
  doc: PDFDocument,
  fonts: Fonts,
  group: string,
  sheet: XSheet,
  accent: string,
  fig: string,
  tr: Translate,
): number {
  const first = doc.getPageCount() + 2; // + cover and contents
  const page = () => paperPage(doc, fonts);
  if (drawable(sheet.chart)) {
    const p = page();
    header(p, group, sheet, fig, sheet.title);
    const unit = drawChart(
      p,
      sheet.chart,
      { x: MARGIN, y: VISUAL_Y, w: W, h: VISUAL_BOTTOM - VISUAL_Y - 20 },
      accent,
    );
    unitNote(p, tr('export.unitNote', { unit: tr(`units.${unit}`) }));
    source(p, sheet.source, VISUAL_BOTTOM - 14);
    return first;
  }
  const unit = tableUnitFor(moneyAmounts(sheet.rows));
  const kept = sheet.deckRows ?? sheet.rows.map((_, i) => i);
  const probe = new Painter(doc.addPage([PAGE_W, PAGE_H]), fonts);
  const chunks = paginate(probe, sheet, kept, W, VISUAL_BOTTOM - VISUAL_Y - 20, unit);
  doc.removePage(doc.getPageCount() - 1);
  chunks.forEach((rows, i) => {
    const p = page();
    header(p, group, sheet, fig, i > 0 ? `${sheet.title} ${tr('export.continued')}` : sheet.title);
    unitNote(p, tr('export.unitNote', { unit: tr(`units.${unit}`) }));
    const h = drawTable(p, sheet, rows, { x: MARGIN, y: VISUAL_Y, w: W, h: 0 }, unit);
    source(p, sheet.source, VISUAL_Y + h);
  });
  return first;
}

async function embedLogo(doc: PDFDocument, logo: string | null): Promise<PDFImage | null> {
  if (!logo?.startsWith('data:image/png;base64,')) return null;
  try {
    return await doc.embedPng(logo);
  } catch {
    return null;
  }
}

/**
 * Writes the pages as an A4 landscape report (EX-E01): cover, contents,
 * one page per view (message title, subtitle, vector chart or table,
 * source under the visual), the comments, and page numbers.
 */
export async function writePdf(
  pages: XPage[],
  ctx: ExportContext,
  tr: Translate,
  files: FontFiles,
  extras: PdfExtras = {},
): Promise<Uint8Array> {
  const [{ PDFDocument, rgb }, { default: fontkit }] = await Promise.all([
    import('pdf-lib'),
    import('@pdf-lib/fontkit'),
  ]);
  const doc = await PDFDocument.create();
  doc.registerFontkit(fontkit);
  // Whole fonts: subsetting with fontkit drops glyphs of some lines. No
  // contextual alternates nor ligatures: Inter's turn « (+ » and Source
  // Serif's « ff », « fi » into glyphs PDF viewers lose.
  const options = { subset: false, features: { calt: false, liga: false } };
  const fonts: Fonts = {
    regular: await doc.embedFont(woffToSfnt(files.regular), options),
    bold: await doc.embedFont(woffToSfnt(files.bold), options),
    title: await doc.embedFont(woffToSfnt(files.title), options),
    rgb,
  };
  const title = pages.map((p) => p.title).join(' · ');
  doc.setTitle(`${ctx.holdingName} — ${title}`);
  doc.setAuthor(ctx.author);
  doc.setCreator('Consolida');
  doc.setProducer('Consolida');
  doc.setCreationDate(new Date(ctx.generatedAt));
  const accent = hex(ctx.accent);
  const logo = await embedLogo(doc, ctx.logo);
  cover(doc, fonts, pages, ctx, extras, logo, tr);
  const entries: Entry[] = [];
  let n = 0;
  const figure = (continues = false) => {
    if (!continues) n++;
    const fig = tr('export.pdf.figure', { n: String(n) });
    return continues ? `${fig} ${tr('export.continued')}` : fig;
  };
  for (const page of pages)
    for (const sheet of page.sheets)
      entries.push({
        title: sheet.title,
        group: page.title,
        page: sheetPages(doc, fonts, page.title, sheet, accent, figure(sheet.continues), tr),
      });
  if (extras.notes && extras.notes.rows.length > 0) {
    const group = tr('export.pdf.notes');
    entries.push({
      title: extras.notes.title,
      group,
      page: sheetPages(doc, fonts, group, extras.notes, accent, figure(), tr),
    });
  }
  contents(doc, fonts, entries, tr);
  footers(doc, fonts, ctx, logo, tr);
  return doc.save();
}
