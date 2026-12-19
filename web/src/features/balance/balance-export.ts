import type { BalanceRow } from '@/backend/generated/BalanceRow';
import type { BalanceView } from '@/backend/generated/BalanceView';
import { money, text, type XCell, type XPage } from '@/features/export/document';
import type { Tr } from '@/features/statements/statements-export';

/**
 * Consolidated trial balance in a workbook: one column per entity, the
 * aggregate, the eliminations and the group total; then the reciprocal
 * pairs with their gaps.
 */
export function balancePage(v: BalanceView, tr: Tr, currency: string, en: boolean): XPage {
  const scope = `${v.version} · ${v.period ?? '—'} · ${currency}`;
  const source = tr('balance.export.source');
  const label = (r: BalanceRow) =>
    r.kind === 'ACCOUNT'
      ? `${r.code} ${(en ? r.labelEn : r.labelFr) || ''}`.trim()
      : tr(`balance.rows.${r.kind}`);
  const line = (r: BalanceRow, name: string): XCell[] => [
    text(name),
    ...r.entities.map((c) => money(c)),
    money(r.aggregate),
    money(r.eliminations),
    money(r.consolidated),
  ];
  const rows = [...v.rows.map((r) => line(r, label(r))), line(v.total, tr('balance.table.total'))];
  const bold = v.rows.flatMap((r, i) => (r.kind === 'ACCOUNT' ? [] : [i])).concat([v.rows.length]);
  return {
    page: 'BALANCE',
    title: tr('balance.title'),
    sheets: [
      {
        name: tr('balance.table.title'),
        title: tr('balance.table.title'),
        subtitle: scope,
        source,
        header: [
          tr('balance.table.account'),
          ...v.entities.map((e) => e.code),
          tr('balance.table.aggregate'),
          tr('balance.table.eliminations'),
          tr('balance.table.consolidated'),
        ],
        rows,
        labelCols: 1,
        bold,
        deckRows: rows.slice(0, 30).map((_, i) => i),
        // Σ entities = aggregate; aggregate + eliminations = consolidated (§6).
        calc: [
          { op: 'add', col: v.entities.length + 1, of: v.entities.map((_, i) => i + 1) },
          { op: 'add', col: v.entities.length + 3, of: [v.entities.length + 1, v.entities.length + 2] },
          { op: 'sum', row: v.rows.length, of: v.rows.map((_, i) => i) },
        ],
      },
      {
        name: tr('balance.pairs.title'),
        title: tr('balance.pairs.title'),
        subtitle: scope,
        source,
        header: [
          tr('balance.pairs.side'),
          tr('balance.pairs.pair'),
          tr('balance.pairs.first'),
          tr('balance.pairs.second'),
          tr('balance.pairs.eliminated'),
          tr('balance.pairs.gap'),
        ],
        rows: v.pairs.map((p) => [
          text(tr(`balance.pairs.sides.${p.side}`)),
          text(`${p.first} ↔ ${p.second}`),
          money(p.firstCents),
          money(p.secondCents),
          money(p.eliminated),
          money(p.gap),
        ]),
        labelCols: 2,
      },
    ],
  };
}
