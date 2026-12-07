import { useMemo, useState } from 'react';
import type { Assignment } from '@/backend/generated/Assignment';
import type { Teacher } from '@/backend/generated/Teacher';
import { Button } from '@/components/ui/button';
import { Input, Select } from '@/components/ui/field';
import { useCodeT } from '@/lib/i18n-helpers';
import { ScaledInput } from './scaled-input';

const PAGE = 25;

interface Props {
  rows: Assignment[];
  teachers: Teacher[];
  disabled: boolean;
  onChange: (index: number, row: Assignment) => void;
}

/** Assignment grid (EX-PE71): teacher, hours and groups of each line. */
export function AssignmentsEditor({ rows, teachers, disabled, onChange }: Props) {
  const { t, tc } = useCodeT();
  const [query, setQuery] = useState('');
  const [onlyEmpty, setOnlyEmpty] = useState(false);
  const [page, setPage] = useState(0);
  const matches = useMemo(() => {
    const q = query.trim().toLowerCase();
    return rows
      .map((r, i) => ({ r, i }))
      .filter(({ r }) => !onlyEmpty || !r.teacher)
      .filter(
        ({ r }) =>
          !q ||
          [r.moduleCode, r.moduleLabel, r.element, r.teacher, r.nature].some((x) =>
            x.toLowerCase().includes(q),
          ),
      );
  }, [rows, query, onlyEmpty]);
  const pages = Math.max(1, Math.ceil(matches.length / PAGE));
  const current = Math.min(page, pages - 1);
  const shown = matches.slice(current * PAGE, current * PAGE + PAGE);
  const col = (k: string) => tc(`pedagogy.export.cols.${k}`);
  return (
    <div className="flex flex-col gap-3" data-testid="hyp-assignments">
      <div className="flex flex-wrap items-center gap-3">
        <Input
          value={query}
          placeholder={t('pedagogy.edit.search')}
          aria-label={t('pedagogy.edit.search')}
          onChange={(e) => {
            setQuery(e.target.value);
            setPage(0);
          }}
          className="max-w-xs"
        />
        <label className="flex items-center gap-2 text-small text-text-2">
          <input
            type="checkbox"
            checked={onlyEmpty}
            onChange={(e) => {
              setOnlyEmpty(e.target.checked);
              setPage(0);
            }}
            data-testid="hyp-only-empty"
          />
          {t('pedagogy.edit.onlyEmpty')}
        </label>
        <span className="text-caption text-text-3">
          {t('pedagogy.edit.lines', { count: matches.length })}
        </span>
      </div>
      <div tabIndex={0} className="scroll-region overflow-x-auto">
        <table className="w-full min-w-[860px] text-small">
          <thead className="text-caption uppercase tracking-wide text-text-3">
            <tr>
              {['year', 'semester', 'module', 'nature', 'teacher', 'status', 'hours', 'groups'].map((k) => (
                <th key={k} className="py-2 px-2 text-start font-medium first:ps-0">
                  {col(k)}
                </th>
              ))}
            </tr>
          </thead>
          <tbody>
            {shown.map(({ r, i }) => (
              <tr key={r.id} className="border-t border-border" data-testid={`hyp-assignment-${r.id}`}>
                <td className="py-1.5 pe-2 tabular">{r.year}</td>
                <td className="py-1.5 px-2 tabular">S{r.semester}</td>
                <td className="max-w-[260px] truncate py-1.5 px-2" title={`${r.moduleCode} · ${r.element}`}>
                  {r.element || r.moduleLabel}
                </td>
                <td className="py-1.5 px-2">{r.nature}</td>
                <td className="py-1.5 px-2">
                  <Select
                    value={r.teacher}
                    disabled={disabled}
                    aria-label={`${col('teacher')} — ${r.id}`}
                    className="h-8 w-36"
                    onChange={(e) => {
                      const teacher = teachers.find((x) => x.code === e.target.value);
                      onChange(i, { ...r, teacher: e.target.value, status: teacher?.status ?? r.status });
                    }}
                  >
                    <option value="">{t('pedagogy.edit.toAssign')}</option>
                    {r.teacher && !teachers.some((x) => x.code === r.teacher) ? (
                      <option value={r.teacher}>{t('pedagogy.edit.unknown', { code: r.teacher })}</option>
                    ) : null}
                    {teachers.map((x) => (
                      <option key={x.code} value={x.code}>
                        {x.code}
                      </option>
                    ))}
                  </Select>
                </td>
                <td className="py-1.5 px-2 text-text-2">{tc(`pedagogy.edit.status.${r.status}`)}</td>
                <td className="py-1.5 px-2">
                  <ScaledInput
                    value={r.hours}
                    unit="hours"
                    label={`${col('hours')} — ${r.id}`}
                    disabled={disabled}
                    className="w-20"
                    onChange={(v) => onChange(i, { ...r, hours: v })}
                  />
                </td>
                <td className="py-1.5 ps-2 tabular text-text-2">
                  {r.groupTo >= 99 ? `${r.groupFrom}+` : `${r.groupFrom}–${r.groupTo}`}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      {pages > 1 ? (
        <div className="flex items-center justify-end gap-2 text-small text-text-2">
          <Button variant="ghost" size="sm" disabled={current === 0} onClick={() => setPage(current - 1)}>
            {t('pedagogy.edit.previous')}
          </Button>
          <span className="tabular">
            {current + 1} / {pages}
          </span>
          <Button
            variant="ghost"
            size="sm"
            disabled={current >= pages - 1}
            onClick={() => setPage(current + 1)}
          >
            {t('pedagogy.edit.next')}
          </Button>
        </div>
      ) : null}
    </div>
  );
}
