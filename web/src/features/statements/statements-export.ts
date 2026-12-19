import type { StatementLine } from '@/backend/generated/StatementLine';
import type { StatementsView } from '@/backend/generated/StatementsView';
import { money, text, type XCalc, type XCell, type XPage, type XSheet } from '@/features/export/document';

export type Tr = (key: string, params?: Record<string, string>) => string;

/** Rows shown: a dedicated line only when N or N-1 has an amount. */
const shown = (rows: StatementLine[]) =>
  rows.filter((r) => !r.optional || r.net !== 0 || (r.previous ?? 0) !== 0);

/** Rows of a CGNC statement (with gross and depreciation for the assets), totals in bold. */
export function statementRows(rows: StatementLine[], tr: Tr, gross: boolean) {
  const list = shown(rows);
  const cells: XCell[][] = list.map((r) =>
    r.level === 'SECTION'
      ? [text(tr(`statements.rows.${r.key}`))]
      : [
          text(tr(`statements.rows.${r.key}`)),
          ...(gross ? [money(r.gross), money(r.depreciation)] : []),
          money(r.net),
          money(r.previous),
        ],
  );
  const bold = list.flatMap((r, i) => (r.level === 'LINE' ? [] : [i]));
  return { cells, bold };
}

/** The three CGNC statements (assets, liabilities, CPC), N and N-1. */
export function statementSheets(
  v: { assets: StatementLine[]; liabilities: StatementLine[]; income: StatementLine[] },
  tr: Tr,
  names: { assets: string; liabilities: string; income: string },
  scope: string,
  source: string,
): XSheet[] {
  const heading = tr('statements.table.heading');
  const sheet = (name: string, header: string[], s: { cells: XCell[][]; bold: number[] }): XSheet => ({
    name,
    title: name,
    subtitle: scope,
    source,
    header,
    rows: s.cells,
    labelCols: 1,
    bold: s.bold,
    // Assets: net = gross − depreciation (statements/mod.rs).
    ...(header.length === 5 ? { calc: [{ op: 'diff', col: 3, a: 2, b: 1 }] satisfies XCalc[] } : {}),
  });
  return [
    sheet(
      names.assets,
      [
        heading,
        tr('statements.table.gross'),
        tr('statements.table.depreciation'),
        tr('statements.table.netN'),
        tr('statements.table.netPrevious'),
      ],
      statementRows(v.assets, tr, true),
    ),
    sheet(
      names.liabilities,
      [heading, tr('statements.table.n'), tr('statements.table.previous')],
      statementRows(v.liabilities, tr, false),
    ),
    sheet(
      names.income,
      [heading, tr('statements.table.n'), tr('statements.table.previous')],
      statementRows(v.income, tr, false),
    ),
  ];
}

/** Consolidated CGNC statements in a workbook: balance sheet and CPC, N and N-1. */
export function statementsPage(v: StatementsView, tr: Tr, currency: string): XPage {
  const scope = `${v.version} · ${v.period ?? '—'}${v.compare ? ` / ${v.compare}` : ''} · ${currency}`;
  return {
    page: 'STATEMENTS',
    title: tr('statements.title'),
    sheets: statementSheets(
      v,
      tr,
      {
        assets: tr('statements.assets.title'),
        liabilities: tr('statements.liabilities.title'),
        income: tr('statements.income.title'),
      },
      scope,
      tr('statements.export.source'),
    ),
  };
}
