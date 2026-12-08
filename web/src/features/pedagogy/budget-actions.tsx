import { FilePlus2, FileUp } from 'lucide-react';
import { useRef, useState } from 'react';
import type { WorkbookKind } from '@/backend/generated/WorkbookKind';
import { Button } from '@/components/ui/button';
import { Field, Input } from '@/components/ui/field';
import { FormDialog } from '@/components/ui/form-dialog';
import { useToasts } from '@/components/ui/toast';
import { ReadError } from '@/features/import/workbook';
import { errorMessage } from '@/lib/errors';
import { useCodeT } from '@/lib/i18n-helpers';
import { usePedagogyCreate, usePedagogyImport } from './use-pedagogy';

interface Props {
  /** No statistical budget yet: one can be started in the application. */
  canCreate: boolean;
  onImported: (kind: WorkbookKind) => void;
  onCreated: () => void;
  onError: (message: string | null) => void;
}

/** Import of a reference workbook, or a budget started from scratch (v1.2). */
export function BudgetActions({ canCreate, onImported, onCreated, onError }: Props) {
  const { t, tc } = useCodeT();
  const push = useToasts((s) => s.push);
  const input = useRef<HTMLInputElement>(null);
  const importer = usePedagogyImport();
  const creator = usePedagogyCreate();
  const [open, setOpen] = useState(false);
  const [name, setName] = useState('');
  const onFile = (file: File | undefined) => {
    if (!file) return;
    onError(null);
    importer.mutate(file, {
      onSuccess: (r) => {
        onImported(r.kind);
        push({
          text: t('pedagogy.import.success', {
            method: tc(`pedagogy.methods.${r.kind}`),
            count: r.warnings,
            gaps: r.concordance.gaps,
            checked: r.concordance.checked,
          }),
        });
      },
      onError: (e) => onError(e instanceof ReadError ? tc(e.key) : errorMessage(t, e)),
    });
  };
  const close = () => {
    setOpen(false);
    setName('');
    creator.reset();
  };
  const create = () =>
    creator.mutate(name.trim(), {
      onSuccess: () => {
        close();
        onCreated();
        push({ text: t('pedagogy.create.done') });
      },
    });
  return (
    <div className="flex flex-wrap items-center gap-2">
      {canCreate ? (
        <Button variant="secondary" onClick={() => setOpen(true)} data-testid="pedagogy-create">
          <FilePlus2 className="size-4" aria-hidden="true" />
          {t('pedagogy.create.button')}
        </Button>
      ) : null}
      <input
        ref={input}
        type="file"
        accept=".xlsx,.xlsm,.xls,.ods"
        className="sr-only"
        data-testid="pedagogy-file"
        aria-label={t('pedagogy.import.button')}
        onChange={(e) => {
          onFile(e.target.files?.[0]);
          e.target.value = '';
        }}
      />
      <Button
        onClick={() => input.current?.click()}
        disabled={importer.isPending}
        data-testid="pedagogy-import"
      >
        <FileUp className="size-4" aria-hidden="true" />
        {importer.isPending ? t('pedagogy.import.reading') : t('pedagogy.import.button')}
      </Button>
      <FormDialog
        open={open}
        title={t('pedagogy.create.title')}
        body={t('pedagogy.create.body')}
        submitLabel={t('pedagogy.create.submit')}
        cancelLabel={t('settings.cancel')}
        canSubmit={name.trim().length > 0}
        pending={creator.isPending}
        error={creator.error ? errorMessage(t, creator.error) : null}
        testId="pedagogy-create-dialog"
        onSubmit={create}
        onCancel={close}
      >
        <Field label={t('pedagogy.create.name')} help={t('pedagogy.create.nameHelp')}>
          {({ id, describedBy }) => (
            <Input
              id={id}
              aria-describedby={describedBy}
              value={name}
              maxLength={120}
              onChange={(e) => setName(e.target.value)}
              data-testid="pedagogy-create-name"
            />
          )}
        </Field>
      </FormDialog>
    </div>
  );
}
