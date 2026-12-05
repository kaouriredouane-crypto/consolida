import type { KpiReport } from '@/backend/generated/KpiReport';
import type { KpiValue } from '@/backend/generated/KpiValue';
import { bps, money, qty, text, type XCell, type XPage } from '../document';
import type { Kit } from '../kit';

function kpiCell(kpi: KpiValue, v: number | null): XCell {
  if (kpi.unit === 'PERCENT') return bps(v);
  return kpi.unit === 'QUANTITY' ? qty(v) : money(v);
}

/** D07 — indicators of the KPI library, one sheet per section (all sectors, then each sector). */
export function kpisPage(r: KpiReport, kit: Kit, key: string, source: string): XPage {
  const headline = kit.headline(r.headline, key);
  return {
    page: 'KPIS',
    title: kit.tr('sectorKpis.title'),
    sheets: r.sections
      .filter((s) => s.kpis.length > 0)
      .map((s, i) => {
        const name =
          s.sector === 'ALL' ? kit.tr('sectorKpis.sections.ALL') : kit.tr(`sectorsList.${s.sector}`);
        return {
          name,
          title: i === 0 ? headline : name,
          subtitle: kit.scope(kit.tr('sectorKpis.measure')),
          source,
          header: [
            kit.tr('export.indicator'),
            kit.labels.version(r.reference),
            kit.labels.version(r.compare),
            kit.tr('common.variance'),
            kit.tr('common.variancePct'),
          ],
          rows: s.kpis.map((k) => [
            text(kit.tr(`kpiLibrary.${k.code}.label`)),
            kpiCell(k, k.reference),
            kpiCell(k, k.compare),
            kpiCell(k, k.variance),
            k.unit === 'PERCENT' ? { k: 'empty' } : bps(k.varianceBps),
          ]),
          labelCols: 1,
        };
      }),
  };
}
