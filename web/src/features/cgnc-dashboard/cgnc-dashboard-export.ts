import type { CgncDashboardView } from '@/backend/generated/CgncDashboardView';
import type { CgncFigure } from '@/backend/generated/CgncFigure';
import type { CgncIndicator } from '@/backend/generated/CgncIndicator';
import { bps, money, text, type XCell, type XPage, type XSheet } from '@/features/export/document';
import { formatTimes } from '@/lib/format';
import type { Tr } from '@/features/statements/statements-export';

/** An indicator in its own unit: amount, rate, or a multiple shown as text. */
function value(kind: CgncIndicator['kind'], v: number | null): XCell {
  if (v === null) return text(null);
  if (kind === 'AMOUNT') return money(v);
  return kind === 'PERCENT' ? bps(v) : text(formatTimes(v));
}

/**
 * Consolidated dashboard in a workbook: indicators N / N-1, the SIG
 * cascade, the structure, the ESG (TFR and CAF) and the contribution of
 * each entity.
 */
export function cgncDashboardPage(v: CgncDashboardView, tr: Tr, currency: string): XPage {
  const scope = `${v.version} · ${v.period ?? '—'}${v.compare ? ` / ${v.compare}` : ''} · ${currency}`;
  const source = tr('cgncDashboard.source');
  const head = [
    tr('cgncDashboard.table.heading'),
    tr('cgncDashboard.table.n'),
    tr('cgncDashboard.table.previous'),
  ];
  const figures = (name: string, prefix: string, rows: CgncFigure[]): XSheet => ({
    name,
    title: name,
    subtitle: scope,
    source,
    header: [...head, tr('cgncDashboard.table.delta')],
    rows: rows.map((r) => [
      text(tr(`${prefix}.${r.key}`)),
      money(r.value),
      money(r.previous),
      money(r.delta),
    ]),
    labelCols: 1,
    bold: rows.flatMap((r, i) => (r.level === 'LINE' ? [] : [i])),
  });
  const columns = ['revenue', 'valueAdded', 'ebitda', 'netResult'] as const;
  const contributions = [...v.contributions, v.contributionTotal];
  return {
    page: 'CGNC_DASHBOARD',
    title: tr('cgncDashboard.title'),
    sheets: [
      {
        name: tr('cgncDashboard.title'),
        title: tr('cgncDashboard.title'),
        subtitle: scope,
        source,
        header: head,
        rows: v.indicators.map((i) => [
          text(tr(`cgncDashboard.indicators.${i.key}`)),
          value(i.kind, i.value),
          value(i.kind, i.previous),
        ]),
        labelCols: 1,
      },
      {
        name: tr('cgncDashboard.cascadeCard.title'),
        title: tr('cgncDashboard.cascadeCard.title'),
        subtitle: scope,
        source,
        header: [tr('cgncDashboard.table.heading'), tr('cgncDashboard.table.n')],
        rows: v.cascade.map((s) => [text(tr(`cgncDashboard.cascade.${s.code}`)), money(s.amount)]),
        labelCols: 1,
        chart: {
          kind: 'cascade',
          labels: v.cascade.map((s) => tr(`cgncDashboard.cascade.${s.code}`)),
          steps: v.cascade.map((s) => ({ kind: s.kind, amount: s.amount })),
        },
      },
      figures(tr('cgncDashboard.structureCard.assets'), 'cgncDashboard.structure', v.assets),
      figures(tr('cgncDashboard.structureCard.liabilities'), 'cgncDashboard.structure', v.liabilities),
      figures(tr('cgncDashboard.esgCard.tfr'), 'cgncDashboard.esg', v.tfr),
      figures(tr('cgncDashboard.esgCard.caf'), 'cgncDashboard.esg', v.caf),
      {
        name: tr('cgncDashboard.contributionCard.title'),
        title: tr('cgncDashboard.contributionCard.title'),
        subtitle: scope,
        source: tr('cgncDashboard.contributionCard.source'),
        header: [
          tr('cgncDashboard.contribution.entity'),
          ...columns.map((c) => tr(`cgncDashboard.contribution.${c}`)),
        ],
        rows: contributions.map((c, i) => [
          text(
            i === v.contributions.length ? tr('cgncDashboard.contribution.total') : `${c.entity} · ${c.name}`,
          ),
          ...columns.map((k) => money(c[k])),
        ]),
        labelCols: 1,
        bold: [v.contributions.length],
      },
    ],
  };
}
