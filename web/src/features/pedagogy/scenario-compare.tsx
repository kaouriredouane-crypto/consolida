import type { ReactNode } from 'react';
import type { Gap } from '@/backend/generated/Gap';
import type { ScenarioResult } from '@/backend/generated/ScenarioResult';
import type { StatIndicators } from '@/backend/generated/StatIndicators';
import { ChartFrame } from '@/components/ui/chart-frame';
import { StatusChip } from '@/components/ui/status-chip';
import { formatCompact, formatInteger, formatMoney } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { hours4, ppm, ppmPoints } from './format';
import { CostGap } from './gap-chip';

interface Row {
  key: string;
  label: string;
  value: (i: StatIndicators) => string;
  /** Cost rows show the difference with the active scenario. */
  gap?: (g: Gap) => number;
  points?: (g: Gap) => number;
}

/** Active scenario and variants side by side (EX-D08), computed by the core. */
export function ScenarioCompare({ scenarios, source }: { scenarios: ScenarioResult[]; source: string }) {
  const { t, tc } = useCodeT();
  if (scenarios.length < 2) return null;
  const col = (k: string) => tc(`pedagogy.stat.col.${k}`);
  const rows: Row[] = [
    { key: 'headcount', label: col('headcount'), value: (i) => formatInteger(i.headcount) },
    { key: 'hours', label: col('hours'), value: (i) => hours4(i.teachingHours) },
    {
      key: 'vacShare',
      label: t('pedagogy.stat.kpi.vacShare'),
      value: (i) => ppm(i.vacSharePpm),
      points: (g) => g.vacSharePpm,
    },
    {
      key: 'vacations',
      label: col('vacations'),
      value: (i) => formatCompact(i.vacations),
      gap: (g) => g.vacations,
    },
    {
      key: 'internships',
      label: col('internships'),
      value: (i) => formatCompact(i.internships),
      gap: (g) => g.internships,
    },
    { key: 'ras', label: col('ras'), value: (i) => formatCompact(i.ras), gap: (g) => g.ras },
    {
      key: 'cost',
      label: col('cost'),
      value: (i) => formatCompact(i.variableCost),
      gap: (g) => g.variableCost,
    },
    {
      key: 'perStudent',
      label: col('perStudent'),
      value: (i) => formatMoney(i.costPerStudent),
      gap: (g) => g.costPerStudent,
    },
  ];
  const line = (key: string, label: ReactNode, cells: ReactNode[], bold = false) => (
    <tr key={key} className={bold ? 'border-t border-border font-semibold' : 'border-t border-border'}>
      <th scope="row" className="py-2 pe-3 text-start font-normal">
        {label}
      </th>
      {cells}
    </tr>
  );
  const programCodes = scenarios[0]?.programs.map((p) => p.program ?? p.label) ?? [];
  return (
    <ChartFrame
      figure={t('common.figure', { n: 1 })}
      title={t('pedagogy.scenarios.title')}
      subtitle={t('pedagogy.scenarios.subtitle')}
      source={source}
    >
      <div tabIndex={0} className="scroll-region overflow-x-auto" data-testid="scenario-compare">
        <table className="w-full text-small" style={{ minWidth: 200 + scenarios.length * 150 }}>
          <thead>
            <tr className="text-caption uppercase tracking-wide text-text-3">
              <th className="py-2 pe-3 text-start font-medium">{t('pedagogy.scenarios.indicator')}</th>
              {scenarios.map((s) => (
                <th key={s.code} scope="col" className="px-2 py-2 text-end font-medium normal-case">
                  <span className="flex flex-col items-end gap-1">
                    <span className="text-small font-semibold text-text">{s.code}</span>
                    {s.active ? (
                      <StatusChip tone="accent">{t('pedagogy.edit.scenarios.active')}</StatusChip>
                    ) : null}
                  </span>
                </th>
              ))}
            </tr>
          </thead>
          <tbody>
            {rows.map((r) =>
              line(
                r.key,
                r.label,
                scenarios.map((s) => (
                  <td key={s.code} className="px-2 py-2 text-end tabular" data-testid={`scenario-${r.key}`}>
                    <span className="flex flex-col items-end gap-1">
                      {r.value(s.pole)}
                      {!s.active && r.gap ? <CostGap value={r.gap(s.gap)} /> : null}
                      {!s.active && r.points ? (
                        <span className="text-caption text-text-2">{ppmPoints(r.points(s.gap))}</span>
                      ) : null}
                    </span>
                  </td>
                )),
                r.key === 'cost',
              ),
            )}
            {programCodes.map((code, k) =>
              line(
                `p-${code}`,
                t('pedagogy.scenarios.programCost', { program: code }),
                scenarios.map((s) => (
                  <td key={s.code} className="px-2 py-2 text-end tabular text-text-2">
                    {formatCompact(s.programs[k]?.indicators.variableCost ?? 0)}
                  </td>
                )),
              ),
            )}
          </tbody>
        </table>
      </div>
    </ChartFrame>
  );
}
