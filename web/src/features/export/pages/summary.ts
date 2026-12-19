import type { BridgeStep } from '@/backend/generated/BridgeStep';
import type { KpiCard } from '@/backend/generated/KpiCard';
import type { SummaryReport } from '@/backend/generated/SummaryReport';
import type { TopVariance } from '@/backend/generated/TopVariance';
import { bps, money, text, type XCell, type XPage, type XSheet } from '../document';
import type { Kit } from '../kit';
import { cascadeCalc, figuresCalc, figuresCells, figuresHeader, stepLabel } from './common';

/** Value of an indicator in its unit (amount, rate or amount per unit). */
function kpiCell(kpi: KpiCard, v: number | null): XCell {
  return kpi.unit === 'PERCENT' ? bps(v) : money(v);
}

export function kpiLabel(kit: Kit, kpi: KpiCard): string {
  return kpi.code === 'PER_UNIT'
    ? kit.tr('kpis.PER_UNIT', {
        account: kit.labels.account(kpi.account ?? '').replace(/^[^·]*·\s*/, ''),
        driver: kit.driver(kpi.driver).toLowerCase(),
      })
    : kit.tr(`kpis.${kpi.code}`);
}

/** D01 — executive summary: indicators, cascades, flows and top variances (the figures of the screen). */
export function summaryPage(r: SummaryReport, kit: Kit, key: string, source: string): XPage {
  const headline = kit.headline(r.headline, key);
  const cascade = (name: string, steps: BridgeStep[], by: 'line' | 'entity'): XSheet => ({
    name,
    title: kit.tr('summary.waterfallTitleVersions', { reference: r.reference, compare: r.compare }),
    subtitle: kit.scope(kit.tr(by === 'line' ? 'summary.bridgeMeasure' : 'summary.bridgeMeasureEntity')),
    source,
    header: [kit.tr(by === 'line' ? 'summary.byFamily' : 'summary.byEntity'), kit.tr('export.amount')],
    rows: steps.map((s) => [text(stepLabel(kit, s.code, by, r.reference, r.compare)), money(s.amount)]),
    labelCols: 1,
    calc: cascadeCalc(steps),
    chart: {
      kind: 'cascade',
      labels: steps.map((s) => stepLabel(kit, s.code, by, r.reference, r.compare)),
      steps,
    },
  });
  const flowLabel = (id: string): string => {
    if (id === 'INCOME') return kit.tr('subtotals.INCOME');
    const [kind, code = ''] = id.split(':');
    if (kind === 'S') return kit.tr(`subtotals.${code}`);
    if (kind === 'F') return kit.tr(`families.${code}`);
    return kit.labels.family(code);
  };
  const { links, stoppedAt } = r.flows;
  const labels = Object.fromEntries(
    [...new Set(links.flatMap((l) => [l.source, l.target]))].map((id) => [id, flowLabel(id)]),
  );
  const measure = kit.scope(kit.tr('summary.flowsMeasure'));
  const flows: XSheet = {
    name: kit.tr('export.sheets.flows'),
    title: kit.tr('summary.flowsTitle', { compare: r.compare }),
    subtitle: stoppedAt
      ? `${measure} · ${kit.tr('summary.flowsStopped', { balance: kit.tr(`subtotals.${stoppedAt}`) })}`
      : measure,
    source,
    header: [kit.tr('export.flowFrom'), kit.tr('export.flowTo'), kit.tr('export.amount')],
    rows: links.map((l) => [text(labels[l.source]), text(labels[l.target]), money(l.amount)]),
    labelCols: 2,
    chart: { kind: 'flow', links, labels },
  };
  const top = (name: string, items: TopVariance[]): XSheet => ({
    name,
    title: name,
    subtitle: kit.scope(kit.tr('summary.topMeasure')),
    source,
    header: [
      kit.tr('common.account'),
      kit.tr('common.entity'),
      ...figuresHeader(kit, r.reference, r.compare),
    ],
    rows: items.map((i) => [
      text(kit.labels.account(i.account)),
      text(kit.labels.entity(i.entity)),
      ...figuresCells(i),
    ]),
    labelCols: 2,
    calc: figuresCalc(2),
  });
  return {
    page: 'SUMMARY',
    title: kit.tr('summary.title'),
    sheets: [
      {
        name: kit.tr('export.sheets.indicators'),
        title: headline,
        subtitle: kit.scope(kit.tr('export.sheets.indicators')),
        source,
        header: [kit.tr('export.indicator'), ...figuresHeader(kit, r.reference, r.compare)],
        rows: r.kpis.map((k) => [
          text(kpiLabel(kit, k)),
          kpiCell(k, k.reference),
          kpiCell(k, k.compare),
          kpiCell(k, k.variance),
          k.unit === 'PERCENT' ? { k: 'empty' } : bps(k.varianceBps),
        ]),
        labelCols: 1,
        // A KPI's favourable direction depends on the indicator: no colour.
        calc: figuresCalc(1, false),
      },
      cascade(kit.tr('export.sheets.bridgeByLine'), r.waterfallByLine, 'line'),
      // The screen shows both cascades as one figure with a toggle.
      { ...cascade(kit.tr('export.sheets.bridgeByEntity'), r.waterfallByEntity, 'entity'), continues: true },
      ...(links.length > 0 ? [flows] : []),
      top(kit.tr('summary.topUnfavorable'), r.topUnfavorable),
      top(kit.tr('summary.topFavorable'), r.topFavorable),
    ],
  };
}
