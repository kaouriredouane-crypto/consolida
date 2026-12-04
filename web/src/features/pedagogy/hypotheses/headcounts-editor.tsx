import { Select } from '@/components/ui/field';
import { useCodeT } from '@/lib/i18n-helpers';
import { ScaledInput } from './scaled-input';

export interface HeadcountRow {
  label: string;
  detail: string;
  headcount: number;
  /** Statistical method: curriculum followed and those of the program. */
  curriculum?: string;
  curricula?: string[];
}

interface Props {
  rows: HeadcountRow[];
  disabled: boolean;
  onChange: (index: number, headcount: number) => void;
  onCurriculum?: (index: number, curriculum: string) => void;
}

/** Headcount of each cohort and, in the statistical method, its curriculum (EX-PE11). */
export function HeadcountsEditor({ rows, disabled, onChange, onCurriculum }: Props) {
  const { t } = useCodeT();
  return (
    <table className="w-full text-small" data-testid="hyp-headcounts">
      <thead className="text-caption uppercase tracking-wide text-text-3">
        <tr>
          <th className="py-2 pr-3 text-left font-medium">{t('pedagogy.export.cols.cohort')}</th>
          <th className="hidden px-3 py-2 text-left font-medium sm:table-cell">
            {onCurriculum ? t('pedagogy.edit.curricula.program') : t('pedagogy.export.cols.year')}
          </th>
          {onCurriculum ? (
            <th className="px-3 py-2 text-left font-medium">{t('pedagogy.export.cols.curriculum')}</th>
          ) : null}
          <th className="py-2 pl-3 text-right font-medium">{t('pedagogy.export.cols.headcount')}</th>
        </tr>
      </thead>
      <tbody>
        {rows.map((r, i) => (
          <tr key={`${r.label}-${i}`} className="border-t border-border">
            <td className="py-1.5 pr-3">{r.label}</td>
            <td className="hidden px-3 py-1.5 text-text-2 sm:table-cell">{r.detail}</td>
            {onCurriculum ? (
              <td className="px-3 py-1.5">
                <Select
                  value={r.curriculum ?? ''}
                  disabled={disabled}
                  aria-label={`${t('pedagogy.export.cols.curriculum')} — ${r.label}`}
                  className="h-8 w-full max-w-48"
                  data-testid={`hyp-cohort-curriculum-${i}`}
                  onChange={(e) => onCurriculum(i, e.target.value)}
                >
                  {(r.curricula ?? []).map((c) => (
                    <option key={c} value={c}>
                      {c}
                    </option>
                  ))}
                </Select>
              </td>
            ) : null}
            <td className="py-1.5 pl-3 text-right">
              <ScaledInput
                value={r.headcount}
                unit="int"
                label={`${t('pedagogy.export.cols.headcount')} — ${r.label}`}
                disabled={disabled}
                className="w-20 sm:w-28"
                testId={`hyp-headcount-${i}`}
                onChange={(v) => onChange(i, v)}
              />
            </td>
          </tr>
        ))}
      </tbody>
    </table>
  );
}
