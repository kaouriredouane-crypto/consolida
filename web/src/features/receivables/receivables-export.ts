import type { ExportContext } from '@/backend/generated/ExportContext';
import type { ReceivablesView } from '@/backend/generated/ReceivablesView';
import { bps, money, text, type XCell, type XPage } from '@/features/export/document';
import { BUCKET_KEYS, levelKey } from './format';

type Tr = (key: string, params?: Record<string, string>) => string;

/**
 * Customer accounts in a workbook: aged balance, debtors (v2.1.0),
 * provisions and reminders.
 * Customers are identified by their codes only (law 09-08): no name is
 * exported, and the reminder comments are left out when names are masked.
 */
export function receivablesPage(v: ReceivablesView, tr: Tr, ctx: ExportContext, currency: string): XPage {
  const scope = `${v.version} · ${v.period ?? '—'} · ${currency}`;
  const p = v.provision;
  const comments = !ctx.maskNames;
  const entities = v.entities.filter((e) => e.source !== null);
  const aging: XCell[][] = [
    ...entities.map((e) => [
      text(e.entity),
      ...e.amounts.buckets.map((b) => money(b)),
      money(e.amounts.credit),
      money(e.amounts.total),
    ]),
    [
      text(tr('receivables.aging.total')),
      ...v.total.buckets.map((b) => money(b)),
      money(v.total.credit),
      money(v.total.total),
    ],
  ];
  return {
    page: 'RECEIVABLES',
    title: tr('receivables.title'),
    sheets: [
      {
        name: tr('receivables.aging.title'),
        title: tr('receivables.aging.title'),
        subtitle: scope,
        source: tr('receivables.aging.source'),
        header: [
          tr('receivables.aging.entity'),
          ...BUCKET_KEYS.map((k) => tr(`receivables.buckets.${k}`)),
          tr('receivables.aging.credit'),
          tr('receivables.aging.total'),
        ],
        rows: aging,
        labelCols: 1,
        bold: [aging.length - 1],
      },
      {
        name: tr('receivables.debtors.title'),
        title: tr('receivables.debtors.title'),
        subtitle: scope,
        source: tr('receivables.debtors.source'),
        header: [
          tr('receivables.aging.entity'),
          tr('receivables.export.customerCode'),
          ...BUCKET_KEYS.map((k) => tr(`receivables.buckets.${k}`)),
          tr('receivables.aging.credit'),
          tr('receivables.debtors.total'),
          tr('receivables.debtors.share'),
        ],
        rows: v.customers.map((c) => [
          text(c.entity),
          text(c.customer),
          ...c.amounts.buckets.map((b) => money(b)),
          money(c.amounts.credit),
          money(c.amounts.total),
          c.shareBps === null ? { k: 'empty' } : bps(c.shareBps),
        ]),
        labelCols: 2,
      },
      {
        name: tr('receivables.provision.entitiesTitle'),
        title: tr('receivables.provision.entitiesTitle'),
        subtitle: scope,
        source: tr('receivables.provision.entitiesSource'),
        header: [
          tr('receivables.aging.entity'),
          tr('receivables.provision.vat'),
          tr('receivables.provision.base'),
          tr('receivables.provision.proposed'),
          tr('receivables.provision.booked'),
          tr('receivables.provision.adjustment'),
        ],
        rows: [
          ...p.entities.map((e) => [
            text(e.entity),
            bps(e.vatBps),
            money(e.base),
            money(e.proposed),
            money(e.booked),
            money(e.adjustment),
          ]),
          [
            text(tr('receivables.aging.total')),
            { k: 'empty' },
            money(p.base),
            money(p.proposed),
            money(p.booked),
            money(p.adjustment),
          ],
        ],
        labelCols: 1,
        bold: [p.entities.length],
      },
      {
        name: tr('receivables.provision.customersTitle'),
        title: tr('receivables.provision.customersTitle'),
        subtitle: scope,
        source: tr('receivables.provision.customersSource'),
        header: [
          tr('receivables.aging.entity'),
          tr('receivables.export.customerCode'),
          tr('receivables.provision.debit'),
          tr('receivables.debtors.over90'),
          tr('receivables.provision.base'),
          tr('receivables.provision.proposed'),
          tr('receivables.rule.kind'),
          tr('receivables.export.rate'),
        ],
        rows: p.customers.map((c) => [
          text(c.entity),
          text(c.customer),
          money(c.debit),
          money(c.over90),
          money(c.base),
          money(c.proposed),
          text(
            tr(
              !c.rule
                ? 'receivables.rule.grid'
                : c.rule.kind === 'EXCLUDE'
                  ? 'receivables.rule.exclude'
                  : 'receivables.rule.rate',
            ),
          ),
          c.rule?.kind === 'RATE' ? bps(c.rule.rateBps) : { k: 'empty' },
        ]),
        labelCols: 2,
      },
      {
        name: tr('receivables.dunning.title'),
        title: tr('receivables.dunning.title'),
        subtitle: scope,
        source: tr('receivables.dunning.source'),
        header: [
          tr('receivables.aging.entity'),
          tr('receivables.export.customerCode'),
          tr('receivables.debtors.overdue'),
          tr('receivables.debtors.over90'),
          tr('receivables.dunning.proposed'),
          tr('receivables.dunning.last'),
          tr('receivables.dunning.date'),
          ...(comments ? [tr('receivables.dunning.comment')] : []),
        ],
        rows: v.dunning.map((r) => [
          text(r.entity),
          text(r.customer),
          money(r.overdue),
          money(r.over90),
          text(r.proposed ? tr(levelKey(r.proposed)) : null),
          text(r.last ? tr(levelKey(r.last.level)) : tr('receivables.dunning.never')),
          text(r.last?.date),
          ...(comments ? [text(r.last?.comment)] : []),
        ]),
        labelCols: 2,
      },
    ],
  };
}
