import type { IfrsView } from '@/backend/generated/IfrsView';
import { bps, money, text, type XCell, type XPage } from '@/features/export/document';
import { citation, standardName, STANDARDS } from './format';

type Tr = (key: string, params?: Record<string, string>) => string;

/** Account label for the workbook: dedicated label when known, else the code. */
const label = (code: string, tr: Tr) => {
  const key = `ifrs.accounts.${code}`;
  const v = tr(key);
  return v === key ? code : v;
};

/**
 * IFRS restatements in a workbook: proposals and their status, journal
 * lines, lease contracts, IAS 36 tests and the headcount of the census. Neither dates of
 * birth nor salaries are exported (loi 09-08).
 */
export function ifrsPage(v: IfrsView, tr: Tr, currency: string): XPage {
  const scope = `${v.version} · ${v.period ?? '—'} · ${currency}`;
  const source = tr('ifrs.subtitle');
  const items = [...v.items].sort(
    (a, b) =>
      STANDARDS.indexOf(a.proposal.standard) - STANDARDS.indexOf(b.proposal.standard) ||
      a.proposal.entity.localeCompare(b.proposal.entity),
  );
  const lines: XCell[][] = items.flatMap((i) =>
    i.proposal.lines.map((l) => [
      text(i.proposal.entity),
      text(standardName(i.proposal.standard)),
      text(l.code),
      text(label(l.code, tr)),
      money(l.cents > 0 ? l.cents : null),
      money(l.cents < 0 ? -l.cents : null),
    ]),
  );
  return {
    page: 'IFRS',
    title: tr('ifrs.title'),
    sheets: [
      {
        name: tr('ifrs.export.proposals'),
        title: tr('ifrs.tabs.proposals'),
        subtitle: scope,
        source,
        header: [
          tr('ifrs.export.entity'),
          tr('ifrs.export.standard'),
          tr('ifrs.export.citation'),
          tr('ifrs.export.basis'),
          tr('ifrs.export.status'),
          tr('ifrs.effects.equity'),
          tr('ifrs.effects.result'),
          tr('ifrs.effects.oci'),
          tr('ifrs.export.decidedBy'),
          tr('ifrs.export.reason'),
        ],
        rows: items.map((i) => [
          text(i.proposal.entity),
          text(standardName(i.proposal.standard)),
          text(citation(i.proposal.standard, i.proposal.paragraphs)),
          text(tr(`ifrs.basis.${i.proposal.basis}`)),
          text(tr(`ifrs.status.${i.status}`)),
          money(i.proposal.equityOpening),
          money(i.proposal.result),
          money(i.proposal.oci),
          text(i.decidedBy),
          text(i.reason),
        ]),
        labelCols: 5,
      },
      {
        name: tr('ifrs.export.lines'),
        title: tr('ifrs.lines.caption'),
        subtitle: scope,
        source,
        header: [
          tr('ifrs.export.entity'),
          tr('ifrs.export.standard'),
          tr('ifrs.export.code'),
          tr('ifrs.lines.account'),
          tr('ifrs.lines.debit'),
          tr('ifrs.lines.credit'),
        ],
        rows: lines,
        labelCols: 4,
        deckRows: lines.slice(0, 30).map((_, i) => i),
      },
      {
        name: tr('ifrs.export.leases'),
        title: tr('ifrs.leases.title'),
        subtitle: scope,
        source,
        header: [
          tr('ifrs.leases.entity'),
          tr('ifrs.leases.contract'),
          tr('ifrs.leases.start'),
          tr('ifrs.leases.months'),
          tr('ifrs.leases.payment'),
          tr('ifrs.leases.frequency'),
          tr('ifrs.leases.rate'),
          tr('ifrs.leases.liability'),
          tr('ifrs.leases.rou'),
          tr('ifrs.leases.interest'),
        ],
        rows: v.leases.map(({ lease: l, figures: f }) => [
          text(l.entity),
          text(`${l.code} · ${l.label}`),
          text(l.start),
          text(String(l.months)),
          money(l.paymentCents),
          text(tr(`ifrs.frequency.${l.frequency}`)),
          bps(l.rateBps),
          money(f ? f.liabilityClosing : null),
          money(f ? f.rouClosing : null),
          money(f ? f.interest : null),
        ]),
        labelCols: 3,
      },
      {
        name: tr('ifrs.export.impairment'),
        title: tr('ifrs.impairment.title'),
        subtitle: scope,
        source: tr('ifrs.impairment.subtitle'),
        header: [
          tr('ifrs.impairment.unit'),
          tr('ifrs.export.interest'),
          tr('ifrs.export.basis'),
          tr('ifrs.impairment.goodwill'),
          tr('ifrs.impairment.netAssets'),
          tr('ifrs.impairment.goodwillGross'),
          tr('ifrs.impairment.carrying'),
          tr('ifrs.impairment.discount'),
          tr('ifrs.impairment.growth'),
          tr('ifrs.impairment.discountedFlows'),
          tr('ifrs.impairment.terminalValue'),
          tr('ifrs.impairment.valueInUse'),
          tr('ifrs.impairment.impairment'),
        ],
        rows: v.impairments.map((u) => [
          text(u.entity),
          bps(u.interestBps),
          text(tr(u.entered ? 'ifrs.impairment.entered' : 'ifrs.impairment.prefilled')),
          money(u.goodwill),
          money(u.netAssets),
          money(u.goodwillGross),
          money(u.carrying),
          bps(u.dcf.discountBps),
          bps(u.dcf.growthBps),
          money(u.discountedFlows),
          money(u.terminalValue),
          money(u.valueInUse),
          money(u.impairment),
        ]),
        labelCols: 3,
      },
      {
        name: tr('ifrs.export.staff'),
        title: tr('ifrs.staff.title'),
        subtitle: v.version,
        source: tr('ifrs.export.staffSource'),
        header: [tr('ifrs.staff.entity'), tr('ifrs.export.headcount')],
        rows: v.staff.map((c) => [text(c.entity), text(String(c.count))]),
        labelCols: 1,
      },
    ],
  };
}
