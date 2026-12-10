import { useState } from 'react';
import type { Employee } from '@/backend/generated/Employee';
import { Field, Input, Select } from '@/components/ui/field';
import { FormDialog } from '@/components/ui/form-dialog';
import { useCodeT } from '@/lib/i18n-helpers';
import { parseMoney, scaledToText } from '@/lib/parse-input';

const DATE = /^\d{4}-\d{2}-\d{2}$/;

/** One employee of the census (code, dates, salary); never a name. */
export function EmployeeDialog(props: {
  initial: Employee | null;
  entities: string[];
  pending: boolean;
  error: string | null;
  onSubmit: (e: Employee) => void;
  onClose: () => void;
}) {
  const { t } = useCodeT();
  const init = props.initial;
  const [entity, setEntity] = useState(init?.entity ?? props.entities[0] ?? '');
  const [code, setCode] = useState(init?.code ?? '');
  const [birth, setBirth] = useState(init?.birth ?? '');
  const [hire, setHire] = useState(init?.hire ?? '');
  const [salary, setSalary] = useState(init ? scaledToText(init.salaryCents) : '');
  const salaryCents = parseMoney(salary);
  const badDates = DATE.test(birth) && DATE.test(hire) && hire <= birth;
  const canSubmit =
    entity !== '' &&
    code.trim() !== '' &&
    DATE.test(birth) &&
    DATE.test(hire) &&
    !badDates &&
    salaryCents !== null &&
    salaryCents >= 0;
  return (
    <FormDialog
      open
      title={
        init ? t('ifrs.employeeDialog.editTitle', { code: init.code }) : t('ifrs.employeeDialog.newTitle')
      }
      body={t('ifrs.employeeDialog.body')}
      submitLabel={t('ifrs.employeeDialog.submit')}
      cancelLabel={t('settings.cancel')}
      canSubmit={canSubmit}
      pending={props.pending}
      error={props.error}
      testId="ifrs-employee-dialog"
      onCancel={props.onClose}
      onSubmit={() =>
        props.onSubmit({ entity, code: code.trim(), birth, hire, salaryCents: salaryCents ?? 0 })
      }
    >
      <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
        <Field label={t('ifrs.staff.entity')}>
          {({ id }) => (
            <Select
              id={id}
              value={entity}
              data-testid="ifrs-employee-entity"
              onChange={(e) => setEntity(e.target.value)}
            >
              {props.entities.map((e) => (
                <option key={e} value={e}>
                  {e}
                </option>
              ))}
            </Select>
          )}
        </Field>
        <Field label={t('ifrs.staff.code')} help={t('ifrs.employeeDialog.codeHelp')}>
          {({ id, describedBy }) => (
            <Input
              id={id}
              value={code}
              aria-describedby={describedBy}
              data-testid="ifrs-employee-code"
              onChange={(e) => setCode(e.target.value)}
            />
          )}
        </Field>
        <Field label={t('ifrs.staff.birth')}>
          {({ id }) => (
            <Input
              id={id}
              type="date"
              value={birth}
              data-testid="ifrs-employee-birth"
              onChange={(e) => setBirth(e.target.value)}
            />
          )}
        </Field>
        <Field
          label={t('ifrs.staff.hire')}
          error={badDates ? t('ifrs.employeeDialog.invalidDates') : undefined}
        >
          {({ id, describedBy, invalid }) => (
            <Input
              id={id}
              type="date"
              value={hire}
              invalid={invalid}
              aria-describedby={describedBy}
              data-testid="ifrs-employee-hire"
              onChange={(e) => setHire(e.target.value)}
            />
          )}
        </Field>
        <Field
          label={t('ifrs.employeeDialog.salary')}
          error={salaryCents === null && salary !== '' ? t('ifrs.leaseDialog.invalidAmount') : undefined}
        >
          {({ id, describedBy, invalid }) => (
            <Input
              id={id}
              value={salary}
              inputMode="decimal"
              invalid={invalid}
              aria-describedby={describedBy}
              data-testid="ifrs-employee-salary"
              onChange={(e) => setSalary(e.target.value)}
            />
          )}
        </Field>
      </div>
    </FormDialog>
  );
}
