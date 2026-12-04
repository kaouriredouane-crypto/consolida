import { useCodeT } from '@/lib/i18n-helpers';
import { ScaledInput } from './scaled-input';

export interface HeadcountRow {
  label: string;
  detail: string;
  headcount: number;
}

interface Props {
  rows: HeadcountRow[];
  disabled: boolean;
  onChange: (index: number, headcount: number) => void;
}

/** Headcount of each cohort. */
export function HeadcountsEditor({ rows, disabled, onChange }: Props) {
  const { t } = useCodeT();
  return (
    <table className="w-full text-small" data-testid="hyp-headcounts">
      <thead className="text-caption uppercase tracking-wide text-text-3">
        <tr>
          <th className="py-2 pr-3 text-left font-medium">{t('pedagogy.export.cols.cohort')}</th>
          <th className="py-2 px-3 text-left font-medium">{t('pedagogy.export.cols.curriculum')}</th>
          <th className="py-2 pl-3 text-right font-medium">{t('pedagogy.export.cols.headcount')}</th>
        </tr>
      </thead>
      <tbody>
        {rows.map((r, i) => (
          <tr key={`${r.label}-${i}`} className="border-t border-border">
            <td className="py-1.5 pr-3">{r.label}</td>
            <td className="py-1.5 px-3 text-text-2">{r.detail}</td>
            <td className="py-1.5 pl-3 text-right">
              <ScaledInput
                value={r.headcount}
                unit="int"
                label={`${t('pedagogy.export.cols.headcount')} — ${r.label}`}
                disabled={disabled}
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
