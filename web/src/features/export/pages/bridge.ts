import type { BridgeReport } from '@/backend/generated/BridgeReport';
import type { BridgeStep } from '@/backend/generated/BridgeStep';
import { money, qty, text, type XPage, type XSheet } from '../document';
import type { Kit } from '../kit';
import { cascadeCalc, stepLabel } from './common';

/** D03 — variance cascade by line, by entity and by effect, and the volume / mix / price detail. */
export function bridgePage(r: BridgeReport, kit: Kit, key: string, source: string): XPage {
  const end = r.target === 'LANDING' ? kit.tr('bridge.landing') : r.compare;
  const title =
    r.target === 'LANDING'
      ? kit.tr('bridge.chartLanding', { reference: r.reference })
      : kit.tr('summary.waterfallTitleVersions', { reference: r.reference, compare: r.compare });
  const steps = (
    name: string,
    list: BridgeStep[],
    by: 'line' | 'entity' | 'effect',
    headline: string,
  ): XSheet => ({
    name,
    title: headline,
    subtitle: kit.scope(title),
    source,
    header: [name, kit.tr('export.amount')],
    rows: list.map((s) => [text(stepLabel(kit, s.code, by, r.reference, end)), money(s.amount)]),
    labelCols: 1,
    calc: cascadeCalc(list),
    chart: {
      kind: 'cascade',
      labels: list.map((s) => stepLabel(kit, s.code, by, r.reference, end)),
      steps: list,
    },
  });
  const headline = kit.headline(r.headline, key);
  const sheets: XSheet[] = [
    steps(kit.tr('summary.byFamily'), r.byLine, 'line', headline),
    steps(kit.tr('summary.byEntity'), r.byEntity, 'entity', title),
  ];
  if (r.byEffect.length > 0) sheets.push(steps(kit.tr('bridge.byEffect'), r.byEffect, 'effect', title));
  if (r.vpm.length > 0) {
    sheets.push({
      name: kit.tr('bridge.vpmTitle'),
      title: kit.tr('bridge.vpmTitle'),
      subtitle: kit.scope(kit.tr('bridge.vpmHint')),
      source,
      header: [
        kit.tr('common.account'),
        kit.tr('export.driver'),
        `${kit.tr('bridge.quantities')} — ${r.reference}`,
        `${kit.tr('bridge.quantities')} — ${r.compare}`,
        kit.tr('analysis.effects.volume'),
        kit.tr('analysis.effects.mix'),
        kit.tr('analysis.effects.price'),
        kit.tr('common.variance'),
      ],
      rows: r.vpm.map((v) => [
        text(kit.labels.account(v.account)),
        text(kit.driver(v.driver)),
        qty(v.qtyReference),
        qty(v.qtyCompare),
        money(v.volume),
        money(v.mix),
        money(v.price),
        money(v.variance),
      ]),
      labelCols: 1,
      calc: [{ op: 'add', col: 7, of: [4, 5, 6] }],
    });
  }
  return { page: 'BRIDGE', title: kit.tr('bridge.title'), sheets };
}
