import type { StatementLine } from '@/backend/generated/StatementLine';
import type { StatutoryView } from '@/backend/generated/StatutoryView';
import { bps, money, text, type XCell, type XPage, type XSheet } from '@/features/export/document';

type Tr = (key: string, params?: Record<string, string>) => string;

/** Rows shown: a dedicated line only when N or N-1 has an amount. */
const shown = (rows: StatementLine[]) =>
  rows.filter((r) => !r.optional || r.net !== 0 || (r.previous ?? 0) !== 0);

function statement(rows: StatementLine[], tr: Tr, gross: boolean) {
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

/**
 * Statutory consolidation in a workbook: perimeter, balance sheet, CPC,
 * consolidation journal and register of the holding links. Only entity
 * codes are exported, no personal data.
 */
export function statutoryPage(v: StatutoryView, tr: Tr, currency: string): XPage {
  const scope = `${v.version} · ${v.period ?? '—'} · ${currency}`;
  const source = tr('statutory.subtitle');
  const assets = statement(v.assets, tr, true);
  const liabilities = statement(v.liabilities, tr, false);
  const income = statement(v.income, tr, false);
  const sheet = (name: string, header: string[], s: { cells: XCell[][]; bold: number[] }): XSheet => ({
    name,
    title: name,
    subtitle: scope,
    source,
    header,
    rows: s.cells,
    labelCols: 1,
    bold: s.bold,
  });
  const heading = tr('statements.table.heading');
  const journal: XCell[][] = v.journal.map((l) => [
    text(l.subsidiary),
    text(l.holder),
    text(tr(`statutory.steps.${l.step}`)),
    text(
      l.kind === 'ACCOUNT' ? tr('statutory.journal.account', { code: l.code }) : tr(`balance.rows.${l.kind}`),
    ),
    money(l.cents > 0 ? l.cents : null),
    money(l.cents < 0 ? -l.cents : null),
  ]);
  return {
    page: 'STATUTORY',
    title: tr('statutory.title'),
    sheets: [
      {
        name: tr('statutory.export.perimeter'),
        title: tr('statutory.perimeter.title'),
        subtitle: scope,
        source,
        header: [
          tr('statutory.perimeter.entity'),
          tr('statutory.perimeter.method'),
          tr('statutory.perimeter.interest'),
          tr('statutory.perimeter.control'),
          tr('statutory.perimeter.factor'),
          tr('statutory.perimeter.holders'),
        ],
        rows: v.perimeter.map((r) => [
          text(r.entity),
          text(tr(`statutory.methods.${r.method}`)),
          bps(r.interestBps),
          bps(r.controlBps),
          bps(r.factorBps),
          text(r.holders.join(', ')),
        ]),
        labelCols: 2,
      },
      sheet(
        tr('statutory.export.assets'),
        [
          heading,
          tr('statements.table.gross'),
          tr('statements.table.depreciation'),
          tr('statements.table.netN'),
          tr('statements.table.netPrevious'),
        ],
        assets,
      ),
      sheet(
        tr('statutory.export.liabilities'),
        [heading, tr('statements.table.n'), tr('statements.table.previous')],
        liabilities,
      ),
      sheet(
        tr('statutory.export.income'),
        [heading, tr('statements.table.n'), tr('statements.table.previous')],
        income,
      ),
      {
        name: tr('statutory.export.journal'),
        title: tr('statutory.journal.title'),
        subtitle: scope,
        source: tr('statutory.journal.subtitle'),
        header: [
          tr('statutory.journal.subsidiary'),
          tr('statutory.journal.holder'),
          tr('statutory.journal.step'),
          tr('statutory.journal.line'),
          tr('statutory.journal.debit'),
          tr('statutory.journal.credit'),
        ],
        rows: journal,
        labelCols: 4,
        deckRows: journal.slice(0, 30).map((_, i) => i),
      },
      {
        name: tr('statutory.export.register'),
        title: tr('statutory.register.title'),
        subtitle: currency,
        source,
        header: [
          tr('statutory.register.holder'),
          tr('statutory.register.subsidiary'),
          tr('statutory.register.interest'),
          tr('statutory.register.control'),
          tr('statutory.register.joint'),
          tr('statutory.register.acquired'),
          tr('statutory.register.cost'),
          tr('statutory.register.equity'),
          tr('statutory.register.years'),
        ],
        rows: v.links.map((l) => [
          text(l.holder),
          text(l.subsidiary),
          bps(l.interestBps),
          bps(l.controlBps),
          text(tr(l.joint ? 'statutory.register.yes' : 'statutory.register.no')),
          text(l.acquired),
          money(l.costCents),
          money(l.equityCents),
          text(String(l.goodwillYears)),
        ]),
        labelCols: 2,
      },
    ],
  };
}
