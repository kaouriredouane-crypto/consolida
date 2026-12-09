import { Plus, Trash2 } from 'lucide-react';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/field';
import { useCodeT } from '@/lib/i18n-helpers';
import { parsePercent } from '@/lib/parse-input';

export interface ScheduleRow {
  /** `AAAA-MM`. */
  period: string;
  /** Share of the cost, as typed (`30`, `33,33`). */
  share: string;
}

/** Total in basis points; `null` while one share is invalid. */
export function scheduleTotal(rows: ScheduleRow[]): number | null {
  let total = 0;
  for (const r of rows) {
    const v = parsePercent(r.share.trim());
    if (v === null || r.period === '') return null;
    total += v;
  }
  return total;
}

/** Payment schedule: months and shares of the cost; empty = 100 % in the month put in service. */
export function ScheduleField(props: {
  rows: ScheduleRow[];
  inService: string;
  onChange: (rows: ScheduleRow[]) => void;
}) {
  const { t } = useCodeT();
  const { rows, onChange } = props;
  const total = scheduleTotal(rows);
  const set = (i: number, patch: Partial<ScheduleRow>) =>
    onChange(rows.map((r, j) => (j === i ? { ...r, ...patch } : r)));
  const add = () => {
    const last = rows[rows.length - 1]?.period || props.inService.slice(0, 7);
    const used = total ?? 0;
    onChange([
      ...rows,
      { period: last, share: used < 10_000 ? String((10_000 - used) / 100).replace('.', ',') : '' },
    ]);
  };
  return (
    <fieldset className="flex flex-col gap-2 sm:col-span-2" data-testid="iv-schedule">
      <legend className="text-small font-medium text-text">{t('investments.editor.schedule')}</legend>
      <p className="text-caption text-text-3">{t('investments.editor.scheduleHelp')}</p>
      {rows.map((r, i) => (
        <div key={i} className="flex items-center gap-2" data-testid={`iv-pay-${i}`}>
          <Input
            type="month"
            value={r.period}
            aria-label={t('investments.editor.payMonth', { n: i + 1 })}
            className="w-44"
            data-testid={`iv-pay-month-${i}`}
            onChange={(e) => set(i, { period: e.target.value })}
          />
          <Input
            value={r.share}
            inputMode="decimal"
            aria-label={t('investments.editor.payShare', { n: i + 1 })}
            className="w-24 text-end tabular"
            data-testid={`iv-pay-share-${i}`}
            onChange={(e) => set(i, { share: e.target.value })}
          />
          <span className="text-small text-text-3">%</span>
          <Button
            variant="ghost"
            size="icon"
            className="size-8"
            aria-label={t('investments.editor.payRemove', { n: i + 1 })}
            onClick={() => onChange(rows.filter((_, j) => j !== i))}
          >
            <Trash2 aria-hidden="true" />
          </Button>
        </div>
      ))}
      <div className="flex flex-wrap items-center gap-3">
        <Button variant="secondary" size="sm" onClick={add} data-testid="iv-pay-add">
          <Plus aria-hidden="true" />
          {t('investments.editor.payAdd')}
        </Button>
        <span
          className={`text-small ${rows.length > 0 && total !== 10_000 ? 'text-negative-text' : 'text-text-3'}`}
          data-testid="iv-pay-total"
        >
          {rows.length === 0
            ? t('investments.editor.payDefault')
            : t('investments.editor.payTotal', {
                total: total === null ? '—' : String(total / 100).replace('.', ','),
              })}
        </span>
      </div>
    </fieldset>
  );
}
