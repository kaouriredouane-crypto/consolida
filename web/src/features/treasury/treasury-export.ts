import type { TreasuryIndicator } from '@/backend/generated/TreasuryIndicator';
import type { TreasuryView } from '@/backend/generated/TreasuryView';
import { bps, money, qty, text, type XCell, type XPage } from '@/features/export/document';
import type { Tr } from '@/features/statements/statements-export';

/** Days are held in tenths; a quantity cell holds hundredths. */
const days = (tenths: number | null): XCell => qty(tenths === null ? null : tenths * 10);

const value = (unit: TreasuryIndicator['unit'], v: number | null): XCell =>
  unit === 'DAYS' ? days(v) : money(v);

/**
 * Treasury in a workbook: indicators at the closing (delays in days and net
 * cash), the amounts they come from, the monthly trend and the entities.
 */
export function treasuryPage(v: TreasuryView, tr: Tr, currency: string): XPage {
  const scope = `${v.version} · ${v.period ?? '—'} · ${currency}`;
  const source = tr('treasury.source');
  const short = ['dso', 'dpo', 'dio', 'cycle', 'wcrDays'] as const;
  return {
    page: 'TREASURY',
    title: tr('treasury.title'),
    sheets: [
      {
        name: tr('treasury.band'),
        title: tr('treasury.band'),
        subtitle: scope,
        source,
        header: [
          tr('treasury.amountsCard.heading'),
          tr('treasury.amountsCard.value'),
          tr('treasury.export.previous'),
        ],
        rows: v.indicators.map((i) => [
          text(tr(`treasury.indicators.${i.key}`)),
          value(i.unit, i.value),
          value(i.unit, i.previous),
        ]),
        labelCols: 1,
      },
      {
        name: tr('treasury.amountsCard.title'),
        title: tr('treasury.amountsCard.title'),
        subtitle: scope,
        source,
        header: [tr('treasury.amountsCard.heading'), tr('treasury.amountsCard.value')],
        rows: v.amounts.map((a) => [text(tr(`treasury.amounts.${a.key}`)), money(a.value)]),
        labelCols: 1,
      },
      {
        name: tr('treasury.delaysCard.title'),
        title: tr('treasury.delaysCard.title'),
        subtitle: scope,
        source,
        header: [
          tr('treasury.amountsCard.heading'),
          tr('treasury.short.dso'),
          tr('treasury.short.dpo'),
          tr('treasury.short.dio'),
          tr('treasury.indicators.netCash'),
        ],
        rows: v.series.map((p) => [text(p.period), days(p.dso), days(p.dpo), days(p.dio), money(p.netCash)]),
        labelCols: 1,
        chart: {
          kind: 'line',
          categories: v.series.map((p) => p.period),
          series: [{ name: tr('treasury.indicators.netCash'), values: v.series.map((p) => p.netCash) }],
        },
      },
      {
        name: tr('treasury.entitiesCard.title'),
        title: tr('treasury.entitiesCard.title'),
        subtitle: scope,
        source: tr('treasury.entitiesCard.source'),
        header: [
          tr('treasury.entitiesCard.entity'),
          tr('treasury.entitiesCard.vat'),
          tr('treasury.entitiesCard.days'),
          ...short.map((k) => tr(`treasury.short.${k}`)),
          tr('treasury.amounts.receivables'),
          tr('treasury.amounts.payables'),
          tr('treasury.amounts.netCash'),
        ],
        rows: v.entities.map((e) => [
          text(`${e.entity} · ${e.name}`),
          bps(e.vatBps),
          text(String(e.days)),
          ...short.map((k) => days(e[k])),
          money(e.receivables),
          money(e.payables),
          money(e.netCash),
        ]),
        labelCols: 1,
      },
    ],
  };
}
