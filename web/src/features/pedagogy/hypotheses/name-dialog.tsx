import { useState } from 'react';
import { Field, Input } from '@/components/ui/field';
import { FormDialog } from '@/components/ui/form-dialog';
import { useCodeT } from '@/lib/i18n-helpers';
import { freeName } from './model-ops';

interface Props {
  open: boolean;
  title: string;
  body: string;
  initial: string;
  /** Names already used (compared without case or outer spaces). */
  taken: string[];
  testId: string;
  onSubmit: (name: string) => void;
  onCancel: () => void;
}

/** Asks for a new name (curriculum version, scenario). */
export function NameDialog({ open, title, body, initial, taken, testId, onSubmit, onCancel }: Props) {
  const { t } = useCodeT();
  const [text, setText] = useState(initial);
  const name = freeName(text, taken);
  const close = () => {
    setText(initial);
    onCancel();
  };
  return (
    <FormDialog
      open={open}
      title={title}
      body={body}
      submitLabel={t('pedagogy.edit.names.ok')}
      cancelLabel={t('settings.cancel')}
      canSubmit={name !== null && name.length <= 200}
      testId={testId}
      onSubmit={() => {
        if (name) onSubmit(name);
        setText(initial);
      }}
      onCancel={close}
    >
      <Field
        label={t('pedagogy.edit.names.label')}
        error={text.trim() && name === null ? t('pedagogy.edit.names.taken') : undefined}
      >
        {({ id, describedBy, invalid }) => (
          <Input
            id={id}
            aria-describedby={describedBy}
            invalid={invalid}
            value={text}
            maxLength={200}
            onChange={(e) => setText(e.target.value)}
            data-testid={`${testId}-input`}
          />
        )}
      </Field>
    </FormDialog>
  );
}
