import type { IfrsLine } from '@/backend/generated/IfrsLine';
import type { IfrsStatementsView } from '@/backend/generated/IfrsStatementsView';
import { money, text, type XCell, type XPage, type XSheet } from '@/features/export/document';
import { stepCitation, stepStandard } from './format';
import { visibleRows } from './ifrs-statement-table';

type Tr = (key: string, params?: Record<string, string>) => string;

/**
 * Consolidated IFRS statements in a workbook: financial position, profit or
 * loss and comprehensive income (N / N-1), and the bridge from CGNC.
 */
export function ifrsStatementsPage(v: IfrsStatementsView, tr: Tr, currency: string): XPage {
  const mode = tr(v.simulate ? 'ifrsStatements.mode.simulation' : 'ifrsStatements.mode.validated');
  const scope = (previous: string | null) =>
    `${v.version} · ${v.period ?? '—'} · N-1 ${previous ?? '—'} · ${currency} · ${mode}`;
  const source = tr('ifrsStatements.subtitle');
  const header = [
    tr('ifrsStatements.table.heading'),
    tr('ifrsStatements.table.n'),
    tr('ifrsStatements.table.previous'),
  ];
  const statement = (name: string, title: string, parts: IfrsLine[][], previous: string | null): XSheet => {
    const rows: XCell[][] = [];
    const bold: number[] = [];
    for (const r of parts.flatMap(visibleRows)) {
      if (r.level !== 'LINE') bold.push(rows.length);
      const label = tr(`ifrsStatements.rows.${r.key}`);
      rows.push(
        r.level === 'SECTION'
          ? [text(label), text(''), text('')]
          : [text(label), money(r.cents), money(r.previous)],
      );
    }
    return {
      name,
      title,
      subtitle: scope(previous),
      source,
      header,
      rows,
      bold,
      labelCols: 1,
      widths: [3, 1, 1],
    };
  };
  const b = v.bridge;
  const bridgeRows: XCell[][] = [
    [
      text(tr('ifrsStatements.bridge.cgnc')),
      text(''),
      text(''),
      money(b.cgncResult),
      money(null),
      money(b.cgncEquity),
      money(b.cgncMinority),
    ],
    ...b.rows.map((r) => [
      text(`${stepStandard(r.step)} — ${tr(`ifrsStatements.steps.${r.step}`)}`),
      text(stepCitation(r.paragraphs)),
      money(r.opening),
      money(r.result),
      money(r.oci),
      money(r.closing),
      money(r.minority),
    ]),
    [
      text(tr('ifrsStatements.bridge.ifrs')),
      text(''),
      text(''),
      money(b.ifrsResult),
      money(b.ifrsOci),
      money(b.ifrsEquity),
      money(b.ifrsMinority),
    ],
  ];
  return {
    page: 'IFRS_STATEMENTS',
    title: tr('ifrsStatements.title'),
    sheets: [
      statement(
        tr('ifrsStatements.export.position'),
        tr('ifrsStatements.position.title'),
        [v.assets, v.equityLiabilities],
        v.compareSheetPeriod,
      ),
      statement(
        tr('ifrsStatements.export.income'),
        tr('ifrsStatements.income.title'),
        [v.income, v.comprehensive],
        v.compareIncomePeriod,
      ),
      {
        name: tr('ifrsStatements.export.bridge'),
        title: tr('ifrsStatements.bridge.title'),
        subtitle: scope(null),
        source,
        header: [
          tr('ifrsStatements.bridge.step'),
          tr('ifrsStatements.export.citation'),
          tr('ifrsStatements.bridge.opening'),
          tr('ifrsStatements.bridge.result'),
          tr('ifrsStatements.bridge.oci'),
          tr('ifrsStatements.bridge.closing'),
          tr('ifrsStatements.bridge.minority'),
        ],
        rows: bridgeRows,
        bold: [0, bridgeRows.length - 1],
        labelCols: 2,
      },
    ],
  };
}
