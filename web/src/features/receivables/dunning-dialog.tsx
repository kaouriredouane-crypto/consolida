import { useState } from 'react';
import type { DunningLevel } from '@/backend/generated/DunningLevel';
import type { DunningRow } from '@/backend/generated/DunningRow';
import type { DunningSaveRequest } from '@/backend/generated/DunningSaveRequest';
import { Field, Input, Select } from '@/components/ui/field';
import { FormDialog } from '@/components/ui/form-dialog';
import { useCodeT } from '@/lib/i18n-helpers';
import { levelKey } from './format';

const LEVELS: DunningLevel[] = ['FIRST', 'SECOND', 'NOTICE'];

interface Props {
  row: DunningRow;
  /** Default date of a new reminder (closing date of the view). */
  today: string;
  pending: boolean;
  error: string | null;
  onSubmit: (req: DunningSaveRequest) => void;
  onClose: () => void;
}

/** Records the last reminder sent to a customer; the core checks the date and journals it. */
export function DunningDialog({ row, today, pending, error, onSubmit, onClose }: Props) {
  const { t, tc } = useCodeT();
  const [level, setLevel] = useState<DunningLevel>(row.last?.level ?? row.proposed ?? 'FIRST');
  const [date, setDate] = useState(row.last?.date ?? today);
  const [comment, setComment] = useState(row.last?.comment ?? '');
  return (
    <FormDialog
      open
      title={t('receivables.dunning.dialogTitle', { customer: `${row.entity} · ${row.customer}` })}
      body={t('receivables.dunning.dialogBody')}
      submitLabel={t('receivables.dunning.submit')}
      cancelLabel={t('settings.cancel')}
      canSubmit={/^\d{4}-\d{2}-\d{2}$/.test(date)}
      pending={pending}
      error={error}
      testId="rc-dunning-dialog"
      onCancel={onClose}
      onSubmit={() =>
        onSubmit({
          entity: row.entity,
          customer: row.customer,
          action: { level, date, comment: comment.trim() },
        })
      }
    >
      <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
        <Field label={t('receivables.dunning.level')}>
          {({ id }) => (
            <Select
              id={id}
              value={level}
              data-testid="rc-dunning-level"
              onChange={(e) => setLevel(e.target.value as DunningLevel)}
            >
              {LEVELS.map((l) => (
                <option key={l} value={l}>
                  {tc(levelKey(l))}
                </option>
              ))}
            </Select>
          )}
        </Field>
        <Field label={t('receivables.dunning.date')}>
          {({ id }) => (
            <Input
              id={id}
              type="date"
              value={date}
              data-testid="rc-dunning-date"
              onChange={(e) => setDate(e.target.value)}
            />
          )}
        </Field>
        <div className="sm:col-span-2">
          <Field label={t('receivables.dunning.comment')} help={t('receivables.dunning.commentHelp')}>
            {({ id, describedBy }) => (
              <Input
                id={id}
                value={comment}
                maxLength={500}
                aria-describedby={describedBy}
                data-testid="rc-dunning-comment"
                onChange={(e) => setComment(e.target.value)}
              />
            )}
          </Field>
        </div>
      </div>
    </FormDialog>
  );
}
