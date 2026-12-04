import type { ControlsReport } from '@/backend/generated/ControlsReport';
import type { ExportContext } from '@/backend/generated/ExportContext';
import { int, money, text, type XPage, type XSheet } from '../document';
import type { Kit } from '../kit';

/** Login shown in an export: its code when names are masked (EX-E04). */
export function person(ctx: ExportContext, login: string): string {
  return ctx.maskNames ? (ctx.aliases[login] ?? '—') : login;
}

/** D09 — checks, reciprocity of the intragroup flows and import anomalies. */
export function controlsPage(
  r: ControlsReport,
  kit: Kit,
  key: string,
  source: string,
  ctx: ExportContext,
): XPage {
  const sheets: XSheet[] = [
    {
      name: kit.tr('controls.title'),
      title: kit.headline(r.headline, key),
      subtitle: kit.scope(kit.tr('controls.measure'), false),
      source,
      header: [kit.tr('export.check'), kit.tr('export.status'), kit.tr('export.count')],
      rows: r.checks.map((c) => [
        text(kit.tr(`controls.checks.${c.code}.title`)),
        text(kit.tr(`controls.status.${c.status}`)),
        int(c.count),
      ]),
      labelCols: 1,
    },
  ];
  if (r.data.reciprocity.length > 0) {
    sheets.push({
      name: kit.tr('export.sheets.reciprocity'),
      title: kit.tr('export.sheets.reciprocity'),
      subtitle: kit.scope(kit.tr('controls.flow')),
      source,
      header: [
        kit.tr('controls.flow'),
        kit.tr('consolidation.reciprocity.revenue'),
        kit.tr('consolidation.reciprocity.charge'),
        kit.tr('consolidation.reciprocity.gap'),
        kit.tr('consolidation.reciprocity.status'),
      ],
      rows: r.data.reciprocity.map((x) => [
        text(`${kit.labels.entity(x.seller)} → ${kit.labels.entity(x.buyer)}`),
        money(x.revenue),
        money(x.charge),
        money(x.gap),
        text(kit.tr(`consolidation.reciprocity.statuses.${x.status}`)),
      ]),
      labelCols: 1,
    });
  }
  if (r.imports.length > 0) {
    sheets.push({
      name: kit.tr('export.sheets.imports'),
      title: kit.tr('export.sheets.imports'),
      subtitle: kit.scope(kit.tr('controls.measure'), false),
      source,
      header: [
        kit.tr('export.batch'),
        kit.tr('export.file'),
        kit.tr('export.importedAt'),
        kit.tr('export.importedBy'),
        kit.tr('export.anomaly'),
      ],
      rows: r.imports.map((b) => [
        int(b.batch),
        text(b.fileName),
        text(b.createdAt.slice(0, 10)),
        text(person(ctx, b.createdBy)),
        text(kit.tr(`controls.reasons.${b.reason}`, { count: String(b.count) })),
      ]),
      labelCols: 1,
    });
  }
  return { page: 'CONTROLS', title: kit.tr('controls.title'), sheets };
}
