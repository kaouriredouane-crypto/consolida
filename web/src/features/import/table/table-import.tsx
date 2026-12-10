import { CheckCircle2, History, Plus, RotateCcw } from 'lucide-react';
import { useState } from 'react';
import type { TableKind } from '@/backend/generated/TableKind';
import { Button } from '@/components/ui/button';
import { Field, Select } from '@/components/ui/field';
import { Stepper } from '@/components/ui/stepper';
import { errorMessage } from '@/lib/errors';
import { formatInteger } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { useCan, useStructure } from '@/project/use-project';
import { useSettings } from '../../settings/use-settings';
import { FileStep } from '../wizard/file-step';
import { isEntityData, useWizard } from '../wizard/store';
import { discardImport, useStageSheet } from '../wizard/use-import';
import { TableColumns } from './table-columns';
import { TableResults } from './table-results';
import { useAnalyzeTable, useCheckTable, useCommitTable } from './use-table';

/**
 * Import of a reference table (exchange rates, entities, business units):
 * the file, then the columns with the row-by-row check, then the commit.
 */
export function TableImport({ kind, onHistory }: { kind: TableKind; onHistory: () => void }) {
  const { t, tc } = useCodeT();
  const canManage = useCan('MANAGE_STRUCTURE');
  const canEditData = useCan('EDIT_DATA');
  const canSalaries = useCan('VIEW_SALARIES');
  // The register of fixed assets and the planned investments are data of the entities.
  // The census holds salaries (loi 09-08): salary roles only.
  const canEdit = kind === 'EMPLOYEES' ? canSalaries : isEntityData(kind) ? canEditData : canManage;
  const structure = useStructure().data;
  const versions = useSettings().data?.settings.versions ?? [];
  const { file, sheet, stage, table, tableCheck, tableDone } = useWizard();
  const staging = useStageSheet(structure, versions);
  const analyze = useAnalyzeTable();
  const check = useCheckTable();
  const commit = useCommitTable();
  const [error, setError] = useState<string | null>(null);
  const step = stage && table ? 1 : 0;

  const stageSheet = (name: string) => {
    setError(null);
    staging.mutate(name, {
      onSuccess: () => analyze.mutate(kind, { onError: (e) => setError(errorMessage(t, e)) }),
      onError: (e) => setError(errorMessage(t, e)),
    });
  };
  const rows = file?.workbook.sheets.find((s) => s.name === sheet)?.rows ?? [];

  if (tableDone) {
    return (
      <div
        className="flex flex-col items-center gap-4 rounded-lg border border-border bg-surface px-6 py-10 text-center shadow-card"
        data-testid="table-done"
      >
        <CheckCircle2 className="size-12 text-positive" aria-hidden="true" />
        <h2 className="text-h2 font-semibold">{t('import.table.doneTitle')}</h2>
        <p className="max-w-md text-small text-text-2">
          {t('import.table.doneBody', {
            created: formatInteger(tableDone.created),
            updated: formatInteger(tableDone.updated),
          })}
        </p>
        <div className="flex flex-wrap justify-center gap-2">
          <Button variant="secondary" onClick={onHistory}>
            <History aria-hidden="true" />
            {t('import.commit.history')}
          </Button>
          <Button onClick={() => void discardImport()} data-testid="table-again">
            <Plus aria-hidden="true" />
            {t('import.commit.again')}
          </Button>
        </div>
      </div>
    );
  }

  return (
    <div className="overflow-hidden rounded-lg border border-border bg-surface shadow-card">
      <div className="grid lg:grid-cols-[232px_minmax(0,1fr)]">
        <div className="border-b border-border p-4 lg:border-e lg:border-b-0">
          <Stepper
            label={tc(`import.kinds.${kind}.title`)}
            steps={[t('import.steps.1'), t('import.table.stepColumns')]}
            current={step}
          />
        </div>
        <section className="min-w-0 p-6" aria-live="polite" data-testid={`table-step-${step + 1}`}>
          {!canEdit ? (
            <p
              className="mb-4 rounded-sm bg-surface-2 px-4 py-2.5 text-small text-text-2"
              data-testid="table-readonly"
            >
              {isEntityData(kind) ? t('import.table.readOnlyData') : t('import.table.readOnly')}
            </p>
          ) : null}
          {step === 0 ? (
            <FileStep
              staging={staging.isPending || analyze.isPending}
              onRead={(sheets) => {
                const first = useWizard
                  .getState()
                  .file?.workbook.sheets.find((s) => s.rows.some((r) => r.some(Boolean)));
                if (canEdit) stageSheet(first?.name ?? sheets[0] ?? '');
              }}
            />
          ) : null}
          {step === 1 && table ? (
            <div className="flex flex-col gap-5">
              <div>
                <h2 className="text-h2 font-semibold">{t('import.table.columnsTitle')}</h2>
                <p className="mt-1 text-small text-text-2">{tc(`import.kinds.${kind}.hint`)}</p>
              </div>
              {(file?.workbook.sheets.length ?? 0) > 1 ? (
                <div className="max-w-xs">
                  <Field label={t('import.range.sheet')}>
                    {(p) => (
                      <Select
                        id={p.id}
                        value={sheet}
                        onChange={(e) => stageSheet(e.target.value)}
                        data-testid="table-sheet"
                      >
                        {file?.workbook.sheets.map((s) => (
                          <option key={s.name} value={s.name}>
                            {s.name}
                          </option>
                        ))}
                      </Select>
                    )}
                  </Field>
                </div>
              ) : null}
              <TableColumns config={table} rows={rows} onChange={(c) => check.mutate(c)} />
              {check.isError ? (
                <p role="alert" className="text-small text-negative" data-testid="table-config-error">
                  {errorMessage(t, check.error)}
                </p>
              ) : null}
              {tableCheck ? <TableResults check={tableCheck} /> : null}
              {commit.isError ? (
                <p role="alert" className="text-small text-negative">
                  {errorMessage(t, commit.error)}
                </p>
              ) : null}
            </div>
          ) : null}
          {error ? (
            <p
              role="alert"
              className="mt-4 rounded-sm bg-negative/10 px-4 py-2.5 text-small text-negative-text"
              data-testid="table-error"
            >
              {error}
            </p>
          ) : null}
        </section>
      </div>
      {stage ? (
        <footer className="sticky bottom-0 flex items-center justify-between gap-3 border-t border-border bg-surface px-6 py-3">
          <Button variant="ghost" onClick={() => void discardImport()} data-testid="table-restart">
            <RotateCcw aria-hidden="true" />
            <span className="max-sm:sr-only">{t('import.restart')}</span>
          </Button>
          <Button
            disabled={
              !canEdit ||
              !table ||
              !tableCheck ||
              tableCheck.blocking ||
              commit.isPending ||
              !tableCheck.rows.length
            }
            onClick={() => table && commit.mutate(table)}
            data-testid="table-commit"
          >
            <CheckCircle2 aria-hidden="true" />
            {commit.isPending
              ? t('import.commit.pending')
              : t('import.table.commit', {
                  count: formatInteger((tableCheck?.created ?? 0) + (tableCheck?.updated ?? 0)),
                })}
          </Button>
        </footer>
      ) : null}
    </div>
  );
}
