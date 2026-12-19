import type { ExportContext } from '@/backend/generated/ExportContext';
import type { Unit } from '@/lib/format';
import type { XPage, XSheet } from './document';
import { addChart, drawable, type Box } from './pptx/chart';
import { cover, footer, heading, M, paperSlide, W } from './pptx/layout';
import { divider, summary } from './pptx/sections';
import { hex } from './pptx/palette';
import { patchCharts } from './pptx/patch';
import { addTable, tableChunks } from './pptx/table';
import { moneyAmounts, tableUnitFor } from './pptx/units';

type Translate = (key: string, values?: Record<string, string>) => string;

/** Area of the exhibit, between the heading and the source line. */
const CONTENT: Box = { x: M, y: 2.12, w: W - 2 * M, h: 4.28 };

/** One slide to write: a view, or one part of a long table. */
interface SlidePlan {
  page: XPage;
  sheet: XSheet;
  rows: number[];
  part: number;
  parts: number;
}

/** Slides of the pages: a chart slide per charted view, table slides otherwise. */
export function planSlides(pages: XPage[]): SlidePlan[] {
  return pages.flatMap((page) =>
    page.sheets.flatMap((sheet) => {
      if (drawable(sheet.chart)) return [{ page, sheet, rows: [], part: 1, parts: 1 }];
      const kept = sheet.deckRows ?? sheet.rows.map((_, i) => i);
      const chunks = tableChunks(kept.length);
      return chunks.map((idx, i) => ({
        page,
        sheet,
        rows: idx.map((j) => kept[j] ?? 0),
        part: i + 1,
        parts: chunks.length,
      }));
    }),
  );
}

function escapeXml(s: string): string {
  return s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
}

/** PNG data of the holding logo; other formats are left out of the slides. */
function pngLogo(logo: string | null): string | null {
  return logo?.startsWith('data:image/png;base64,') ? logo.slice('data:'.length) : null;
}

/**
 * Order of the deck: cover, executive summary (when there is a story to
 * tell, i.e. two views or more), then for each page a divider (when the
 * deck has several pages) and its slides. Returns the page number of the
 * first slide of every view, for the summary.
 */
export function deckOutline(pages: XPage[], plans: SlidePlan[]) {
  const withSummary = new Set(plans.map((p) => p.sheet)).size > 1;
  const withDividers = pages.length > 1;
  const items: { title: string; page: number }[] = [];
  let n = withSummary ? 2 : 1;
  let current: XPage | null = null;
  for (const plan of plans) {
    if (withDividers && plan.page !== current) n++;
    current = plan.page;
    n++;
    if (plan.part === 1) items.push({ title: plan.sheet.title, page: n });
  }
  // Two views with the same message (a cascade by line and by entity) are
  // told apart by the name of the view.
  const views = plans.filter((p) => p.part === 1).map((p) => p.sheet);
  const titles = items.map((it) => it.title);
  items.forEach((it, i) => {
    const twin = titles.some((t, j) => j !== i && t === titles[i]);
    if (twin) it.title = `${it.title} — ${views[i]?.name ?? ''}`;
  });
  return { withSummary, withDividers, items };
}

/**
 * Writes the pages as a .pptx file (EX-E02) laid out as a consulting deck:
 * a cover in the holding colour, an executive summary of the message
 * titles, section dividers, then one slide per view with tracker, message
 * title, native chart or table, unit, source, confidential footer and page
 * number.
 */
export async function writePptx(pages: XPage[], ctx: ExportContext, tr: Translate): Promise<Uint8Array> {
  const { default: Pptx } = await import('pptxgenjs');
  const pptx = new Pptx();
  pptx.layout = 'LAYOUT_WIDE';
  pptx.author = ctx.author;
  // pptxgenjs writes the company into docProps/app.xml without escaping
  // it: « Atlas & Santé » would make the file unreadable.
  pptx.company = escapeXml(ctx.holdingName);
  const title = pages.map((p) => p.title).join(' · ');
  pptx.title = title;
  const accent = hex(ctx.accent);
  const logo = pngLogo(ctx.logo);
  const names = {
    base: tr('export.chart.base'),
    total: tr('export.chart.total'),
    up: tr('export.chart.up'),
    down: tr('export.chart.down'),
  };
  const plans = planSlides(pages);
  const outline = deckOutline(pages, plans);
  cover(pptx, { title, ctx, logo }, tr);
  if (outline.withSummary)
    summary(pptx, outline.items, { tracker: tr('export.deliverable.summary') }, ctx, logo, tr);
  let current: XPage | null = null;
  let fig = 0;
  for (const plan of plans) {
    const { sheet } = plan;
    if (outline.withDividers && plan.page !== current)
      divider(pptx, { number: pages.indexOf(plan.page) + 1, title: plan.page.title }, ctx, logo, tr);
    current = plan.page;
    const slide = paperSlide(pptx);
    if (plan.part === 1 && !sheet.continues) fig++;
    let unit: Unit;
    if (drawable(sheet.chart)) {
      unit = addChart(pptx, slide, sheet.chart, CONTENT, accent, names);
    } else {
      unit = tableUnitFor(moneyAmounts(sheet.rows));
      if (sheet.header.length > 0) addTable(slide, sheet, plan.rows, CONTENT, unit);
    }
    heading(slide, {
      tracker: [
        plan.page.title,
        sheet.name !== plan.page.title ? sheet.name : '',
        plan.parts > 1 ? `${plan.part}/${plan.parts}` : '',
      ]
        .filter(Boolean)
        .join(' · '),
      title: plan.part > 1 ? `${sheet.title} ${tr('export.continued')}` : sheet.title,
      subtitle: sheet.subtitle,
      unit: tr('export.unitNote', { unit: tr(`units.${unit}`) }),
      source: sheet.source,
      fig: [tr('export.pdf.figure', { n: String(fig) }), sheet.continues ? tr('export.continued') : '']
        .filter(Boolean)
        .join(' '),
    });
    footer(slide, ctx, logo, tr);
  }
  const out = (await pptx.write({ outputType: 'uint8array' })) as Uint8Array;
  return patchCharts(out);
}
