import type { PedAlert } from '@/backend/generated/PedAlert';
import type { ProfitRow } from '@/backend/generated/ProfitRow';
import type { Profitability } from '@/backend/generated/Profitability';
import { alertDetail } from '@/features/pedagogy/steering/alert-text';
import { bps, int, money, text, type XCell, type XPage, type XSheet } from '../document';

type Translate = (key: string, values?: Record<string, string>) => string;

/** Millionths (pedagogy engines) → basis points (export cells). */
const ratio = (ppm: number | null): XCell => bps(ppm === null ? null : Math.round(ppm / 100));

export interface SteeringExport {
  profitability: Profitability;
  alerts: PedAlert[];
  headline: string;
  fileName: string;
  methodLabel: string;
}

function profitSheet(
  name: string,
  title: string,
  rows: ProfitRow[],
  total: ProfitRow | null,
  d: SteeringExport,
  tr: Translate,
  source: string,
): XSheet {
  const k = 'pedagogy.steering.profit.col';
  const all = total ? [...rows, total] : rows;
  return {
    name,
    title,
    subtitle: `${tr('pedagogy.steering.profit.subtitle.recomputed')} · ${d.methodLabel}`,
    source,
    header: [
      tr(`${k}.${rows[0]?.cohort !== null && rows[0]?.cohort !== undefined ? 'cohort' : 'program'}`),
      tr(`${k}.headcount`),
      tr(`${k}.fee`),
      tr(`${k}.revenue`),
      tr(`${k}.cost`),
      tr(`${k}.margin`),
      tr(`${k}.rate`),
      tr(`${k}.breakEven`),
      tr(`${k}.safety`),
      tr(`${k}.breakEvenFixed`),
    ],
    rows: all.map((r) => [
      text(r === total ? tr('pedagogy.steering.profit.total') : r.label),
      int(r.headcount),
      money(r.fee),
      money(r.coverage === 'NO_REVENUE' ? null : r.revenue),
      money(r.cost),
      money(r.margin),
      ratio(r.marginRatePpm),
      r.unreachable ? text(tr('pedagogy.steering.profit.unreachable')) : int(r.breakEven),
      int(r.safety),
      int(r.breakEvenFixed),
    ]),
    labelCols: 1,
    bold: total ? [all.length - 1] : [],
    widths: [3, 1.4, 1.6, 1.8, 1.8, 1.8, 1.2, 1.6, 1.6, 1.8],
    chart: {
      kind: 'bar',
      categories: rows.map((r) => r.label),
      series: [{ name: tr(`${k}.margin`), values: rows.map((r) => r.margin) }],
    },
  };
}

/** D08 steering (v1.1): synthesis, alerts centre, margin by program and cohort. */
export function pedagogySteeringPage(d: SteeringExport, tr: Translate): XPage {
  const p = d.profitability;
  const tot = p.total;
  const source = tr('pedagogy.steering.source', { file: d.fileName });
  const kpi = 'pedagogy.steering.kpi';
  const critical = d.alerts.filter((a) => a.severity === 'CRITICAL').length;
  const synthesis: XSheet = {
    name: tr('pedagogy.steering.kicker'),
    title: d.headline,
    subtitle: d.methodLabel,
    source,
    header: [tr('export.indicator'), tr('export.value')],
    rows: [
      [text(tr(`${kpi}.revenue`)), money(tot.coverage === 'NO_REVENUE' ? null : tot.revenue)],
      [text(tr(`${kpi}.cost`)), money(tot.cost)],
      [text(tr(`${kpi}.margin`)), money(tot.margin)],
      [text(tr(`${kpi}.rate`)), ratio(tot.marginRatePpm)],
      [text(tr(`${kpi}.headcount`)), int(tot.headcount)],
      [text(tr(`${kpi}.critical`)), int(critical)],
    ],
    labelCols: 1,
    widths: [3, 2],
  };
  const a = 'pedagogy.steering.alerts';
  const alerts: XSheet = {
    name: tr(`${a}.kicker`),
    title:
      d.alerts.length === 0
        ? tr(`${a}.titleNone`)
        : tr(`${a}.title`, { count: String(d.alerts.length), critical: String(critical) }),
    subtitle: `${tr(`${a}.subtitle`)} · ${d.methodLabel}`,
    source,
    header: [tr('export.severity'), tr('export.alert'), tr('export.subject'), tr('export.detail')],
    rows: d.alerts.map((x) => [
      text(tr(`${a}.severity.${x.severity}`)),
      text(tr(`${a}.codes.${x.code}`)),
      text(x.subject),
      text(alertDetail(x, tr)),
    ]),
    labelCols: 2,
    widths: [1.2, 3, 1.6, 4],
  };
  const sheets = [synthesis, alerts];
  if (p.method === 'STATISTICAL')
    sheets.push(
      profitSheet(
        tr('pedagogy.steering.profit.col.program'),
        tr('pedagogy.steering.profit.programsTitle'),
        p.programs,
        tot,
        d,
        tr,
        source,
      ),
    );
  sheets.push(
    profitSheet(
      tr('pedagogy.steering.profit.col.cohort'),
      tr('pedagogy.steering.profit.cohortsTitle'),
      p.cohorts,
      p.method === 'STATISTICAL' ? null : tot,
      d,
      tr,
      source,
    ),
  );
  return { page: 'PEDAGOGY', title: `${tr('nav.pedagogy')} — ${tr('pedagogy.views.steering')}`, sheets };
}
