import { useState } from 'react';
import type { LevelFigures } from '@/backend/generated/LevelFigures';
import { ChartFrame } from '@/components/ui/chart-frame';
import { Select } from '@/components/ui/field';
import { Skeleton } from '@/components/ui/skeleton';
import { formatCompact, formatInteger, formatMoney, formatSignedCompact } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { hours4 } from './format';
import { CostGap } from './gap-chip';
import { useCurriculumComparison } from './use-pedagogy';

const MINUS = '−';

/** Signed hours (ten-thousandths) → `+120 h`, `−36 h`. */
function signedHours(v: number): string {
  if (v === 0) return hours4(0);
  return `${v > 0 ? '+' : MINUS}${hours4(Math.abs(v))}`;
}

interface Props {
  /** Curricula of each program (from the overview). */
  curricula: Record<string, string[]>;
  source: string;
}

/** Comparator of two curricula of a program, at identical headcounts (EX-PE12). */
export function CurriculumCompare({ curricula, source }: Props) {
  const { t } = useCodeT();
  const programs = Object.keys(curricula).filter((p) => (curricula[p]?.length ?? 0) > 1);
  const [program, setProgram] = useState(programs[0] ?? '');
  const list = curricula[program] ?? [];
  const [pickA, setA] = useState(list[0] ?? '');
  const [pickB, setB] = useState(list[list.length - 1] ?? '');
  const a = list.includes(pickA) ? pickA : (list[0] ?? '');
  const b = list.includes(pickB) ? pickB : (list[list.length - 1] ?? '');
  const query = useCurriculumComparison(program && a && b ? { program, a, b } : null);
  if (programs.length === 0) return null;
  const c = query.data;
  const cell = (f: LevelFigures | null) =>
    f ? (
      <>
        <td className="px-2 py-2 text-end tabular">{hours4(f.teachingHours)}</td>
        <td className="px-2 py-2 text-end tabular">{formatCompact(f.variableCost)}</td>
      </>
    ) : (
      <td colSpan={2} className="px-2 py-2 text-end text-caption text-text-3">
        {t('pedagogy.compare.notDescribed')}
      </td>
    );
  const pick = (
    label: string,
    value: string,
    onChange: (v: string) => void,
    options: string[],
    testId: string,
  ) => (
    <label className="flex flex-col gap-1 text-caption text-text-2">
      {label}
      <Select
        value={value}
        className="h-9 w-44"
        data-testid={testId}
        onChange={(e) => onChange(e.target.value)}
      >
        {options.map((o) => (
          <option key={o} value={o}>
            {o}
          </option>
        ))}
      </Select>
    </label>
  );
  return (
    <ChartFrame
      figure={t('common.figure', { n: 1 })}
      title={t('pedagogy.compare.title')}
      subtitle={t('pedagogy.compare.subtitle')}
      source={source}
    >
      <div className="flex flex-col gap-4" data-testid="curriculum-compare">
        <div className="flex flex-wrap items-end gap-3">
          {pick(t('pedagogy.edit.curricula.program'), program, setProgram, programs, 'compare-program')}
          {pick(t('pedagogy.compare.a'), a, setA, list, 'compare-a')}
          {pick(t('pedagogy.compare.b'), b, setB, list, 'compare-b')}
        </div>
        {!c ? (
          <Skeleton className="h-40 w-full" />
        ) : (
          <>
            <p className="text-small text-text" data-testid="compare-headline">
              {c.commonLevels.length === 0
                ? t('pedagogy.compare.noCommon', { a: c.a, b: c.b })
                : t('pedagogy.compare.headline', {
                    a: c.a,
                    b: c.b,
                    perStudentA: formatMoney(c.commonA.costPerStudent),
                    perStudentB: formatMoney(c.commonB.costPerStudent),
                    levels: c.commonLevels.join(', '),
                  })}
            </p>
            <div tabIndex={0} className="scroll-region overflow-x-auto">
              <table className="w-full min-w-[640px] text-small">
                <thead className="text-caption uppercase tracking-wide text-text-3">
                  <tr>
                    <th rowSpan={2} className="py-2 pe-2 text-start font-medium">
                      {t('pedagogy.compare.level')}
                    </th>
                    <th rowSpan={2} className="px-2 py-2 text-end font-medium">
                      {t('pedagogy.stat.col.headcount')}
                    </th>
                    <th colSpan={2} className="px-2 pt-2 text-end font-medium normal-case">
                      {c.a}
                    </th>
                    <th colSpan={2} className="px-2 pt-2 text-end font-medium normal-case">
                      {c.b}
                    </th>
                    <th rowSpan={2} className="py-2 ps-2 text-end font-medium">
                      {t('pedagogy.compare.gap')}
                    </th>
                  </tr>
                  <tr>
                    {[0, 1].map((k) => (
                      <th key={k} colSpan={2} className="px-2 pb-2 text-end font-medium">
                        {t('pedagogy.stat.col.hours')} · {t('pedagogy.stat.col.cost')}
                      </th>
                    ))}
                  </tr>
                </thead>
                <tbody>
                  {c.levels.map((l) => (
                    <tr key={l.level} className="border-t border-border">
                      <th scope="row" className="py-2 pe-2 text-start font-normal">
                        {t('pedagogy.compare.levelN', { level: l.level })}
                      </th>
                      <td className="px-2 py-2 text-end tabular">{formatInteger(l.headcount)}</td>
                      {cell(l.a)}
                      {cell(l.b)}
                      <td className="py-2 ps-2 text-end">
                        <CostGap value={l.costGap} />
                      </td>
                    </tr>
                  ))}
                  {c.commonLevels.length > 0 ? (
                    <tr className="border-t border-border bg-surface-2/60 font-semibold">
                      <th scope="row" className="py-2 pe-2 text-start">
                        {t('pedagogy.compare.common')}
                      </th>
                      <td className="px-2 py-2 text-end tabular">{formatInteger(c.commonA.headcount)}</td>
                      <td className="px-2 py-2 text-end tabular">{hours4(c.commonA.teachingHours)}</td>
                      <td className="px-2 py-2 text-end tabular">{formatCompact(c.commonA.variableCost)}</td>
                      <td className="px-2 py-2 text-end tabular">{hours4(c.commonB.teachingHours)}</td>
                      <td className="px-2 py-2 text-end tabular">{formatCompact(c.commonB.variableCost)}</td>
                      <td className="py-2 ps-2 text-end">
                        <CostGap value={c.gap.variableCost} testId="compare-gap" />
                      </td>
                    </tr>
                  ) : null}
                </tbody>
              </table>
            </div>
            {c.commonLevels.length > 0 ? (
              <p className="text-caption text-text-2">
                {t('pedagogy.compare.detail', {
                  hours: signedHours(c.gap.teachingHours),
                  perStudent: formatSignedCompact(c.gap.costPerStudent),
                  b: c.b,
                  a: c.a,
                })}
              </p>
            ) : null}
          </>
        )}
      </div>
    </ChartFrame>
  );
}
