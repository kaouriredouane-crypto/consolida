import type { AssetRubric } from '@/backend/generated/AssetRubric';
import type { AssetsView } from '@/backend/generated/AssetsView';
import { money, text, type XPage } from '@/features/export/document';
import type { Tr } from '@/features/statements/statements-export';

const COLUMNS = [
  'grossOpening',
  'acquisitions',
  'disposals',
  'grossClosing',
  'depOpening',
  'dotations',
  'reversals',
  'depClosing',
  'net',
] as const;

/**
 * Fixed assets in a workbook: the tableau des immobilisations by rubric,
 * then the register of the assets with the depreciation of the year.
 */
export function assetsPage(v: AssetsView, tr: Tr, currency: string, en: boolean): XPage {
  const scope = `${v.version} · ${v.closing ?? v.period ?? '—'} · ${v.entity ?? tr('assets.toolbar.group')} · ${currency}`;
  const source = tr('assets.table.source');
  const rubric = (r: AssetRubric, name: string) => [text(name), ...COLUMNS.map((c) => money(r[c]))];
  const rubrics = [
    ...v.rubrics.map((r) => rubric(r, `${r.rubric} ${en ? r.labelEn : r.labelFr}`)),
    rubric(v.total, tr('assets.table.total')),
  ];
  return {
    page: 'ASSETS',
    title: tr('assets.title'),
    sheets: [
      {
        name: tr('assets.table.title'),
        title: tr('assets.table.title'),
        subtitle: scope,
        source,
        header: [tr('assets.table.rubric'), ...COLUMNS.map((c) => tr(`assets.table.${c}`))],
        rows: rubrics,
        labelCols: 1,
        bold: [v.rubrics.length],
        // Net = gross − depreciation at closing; the total sums the rubrics.
        calc: [
          { op: 'diff', col: 9, a: 8, b: 4 },
          { op: 'sum', row: v.rubrics.length, of: v.rubrics.map((_, i) => i) },
        ],
      },
      {
        name: tr('assets.register.title'),
        title: tr('assets.register.title'),
        subtitle: scope,
        source,
        header: [
          tr('assets.register.asset'),
          tr('assets.register.account'),
          tr('assets.register.inService'),
          tr('assets.register.method'),
          tr('assets.register.cost'),
          tr('assets.register.dotation'),
          tr('assets.register.depClosing'),
          tr('assets.register.net'),
        ],
        rows: v.assets.map((a) => [
          text(`${a.asset.entity} · ${a.asset.code} · ${a.asset.label}`),
          text(a.asset.account),
          text(a.asset.inService),
          text(tr(`assets.methods.${a.asset.method}`)),
          money(a.asset.cost),
          money(a.dotation),
          money(a.depClosing),
          money(a.net),
        ]),
        labelCols: 1,
        deckRows: v.assets.slice(0, 30).map((_, i) => i),
        calc: [{ op: 'diff', col: 7, a: 6, b: 4 }],
      },
    ],
  };
}
