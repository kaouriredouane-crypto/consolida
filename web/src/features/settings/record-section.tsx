import { Pencil, Plus, Trash2 } from 'lucide-react';
import { useState, type ReactNode } from 'react';
import type { SettingKind } from '@/backend/generated/SettingKind';
import type { SettingRecord } from '@/backend/generated/SettingRecord';
import { Button } from '@/components/ui/button';
import { ConfirmDialog } from '@/components/ui/confirm-dialog';
import { EmptyState } from '@/components/ui/empty-state';
import { SidePanel } from '@/components/ui/side-panel';
import { errorMessage } from '@/lib/errors';
import { cn } from '@/lib/cn';
import { useCodeT } from '@/lib/i18n-helpers';
import { RecordFields, type FieldSpec } from './record-fields';
import { useDeleteSetting, useSaveSetting } from './use-settings';

export interface Column<T> {
  key: string;
  header: string;
  cell: (row: T) => ReactNode;
  align?: 'end';
  className?: string;
}

interface RecordSectionProps<T> {
  /** Test id prefix and i18n sub-key (`settings.<id>.*`). */
  id: string;
  kind: SettingKind;
  rows: T[];
  keyOf: (row: T) => string;
  columns: Column<T>[];
  blank: () => T;
  canEdit: boolean;
  /** Form fields, possibly depending on the record being edited. */
  fields?: FieldSpec<T>[] | ((draft: T) => FieldSpec<T>[]);
  /** Custom form, instead of `fields`. */
  renderForm?: (
    draft: T,
    setDraft: (next: T) => void,
    isNew: boolean,
    setValidity: (name: string, ok: boolean) => void,
  ) => ReactNode;
  /** Adjusts dependent fields after a change (e.g. target follows scope). */
  normalize?: (next: T, previous: T) => T;
  /** Prepares the record before it is sent (e.g. cleaning helper fields). */
  prepare?: (draft: T) => T;
  toolbar?: ReactNode;
  rowClassName?: (row: T) => string | undefined;
  minWidth?: number;
}

/**
 * Table of one kind of reference record, with its side panel (create,
 * edit) and the delete confirmation. Read-only users see the table only.
 */
export function RecordSection<T>({
  id,
  kind,
  rows,
  keyOf,
  columns,
  blank,
  canEdit,
  fields,
  renderForm,
  prepare,
  normalize,
  toolbar,
  rowClassName,
  minWidth = 640,
}: RecordSectionProps<T>) {
  const { t, tc } = useCodeT();
  const [editing, setEditing] = useState<{ draft: T; isNew: boolean } | null>(null);
  const [invalid, setInvalid] = useState<Set<string>>(new Set());
  const [removing, setRemoving] = useState<T | null>(null);
  const save = useSaveSetting();
  const remove = useDeleteSetting();

  const open = (draft: T, isNew: boolean) => {
    save.reset();
    setInvalid(new Set());
    setEditing({ draft, isNew });
  };
  const setValidity = (name: string, ok: boolean) =>
    setInvalid((prev) => {
      const next = new Set(prev);
      if (ok) next.delete(name);
      else next.add(name);
      return next;
    });
  const submit = () => {
    if (!editing) return;
    const data = prepare ? prepare(editing.draft) : editing.draft;
    save.mutate({ kind, data } as SettingRecord, { onSuccess: () => setEditing(null) });
  };

  return (
    <section className="flex flex-col gap-4" aria-labelledby={`${id}-title`} data-testid={`section-${id}`}>
      <div className="flex flex-col gap-3 sm:flex-row sm:items-end sm:justify-between">
        <div className="min-w-0">
          <h2 id={`${id}-title`} className="text-h2 font-semibold">
            {tc(`settings.${id}.title`)}
          </h2>
          <p className="mt-1 text-small text-text-2">{tc(`settings.${id}.subtitle`)}</p>
        </div>
        {canEdit ? (
          <div className="flex flex-wrap items-center gap-2">
            {toolbar}
            <Button onClick={() => open(blank(), true)} data-testid={`${id}-add`}>
              <Plus aria-hidden="true" />
              {tc(`settings.${id}.add`)}
            </Button>
          </div>
        ) : null}
      </div>
      <div className="relative overflow-x-auto rounded-md border border-border bg-surface shadow-card">
        {rows.length === 0 ? (
          <EmptyState title={tc(`settings.${id}.emptyTitle`)} body={tc(`settings.${id}.emptyBody`)} />
        ) : (
          <table className="w-full text-body" style={{ minWidth }} data-testid={`${id}-table`}>
            <thead>
              <tr className="border-b border-border text-text-3">
                {columns.map((c) => (
                  <th
                    key={c.key}
                    scope="col"
                    className={cn('caption-label px-4 py-3', c.align === 'end' ? 'text-end' : 'text-start')}
                  >
                    {c.header}
                  </th>
                ))}
                {canEdit ? (
                  <th className="w-24">
                    <span className="sr-only">{t('settings.actions')}</span>
                  </th>
                ) : null}
              </tr>
            </thead>
            <tbody>
              {rows.map((row) => (
                <tr
                  key={keyOf(row)}
                  className={cn(
                    'h-[var(--row-height)] border-b border-border last:border-0 hover:bg-surface-2',
                    rowClassName?.(row),
                  )}
                >
                  {columns.map((c, i) => {
                    const Cell = i === 0 ? 'th' : 'td';
                    return (
                      <Cell
                        key={c.key}
                        scope={i === 0 ? 'row' : undefined}
                        className={cn(
                          'px-4',
                          i === 0 && 'text-start font-medium',
                          c.align === 'end' && 'text-end tabular',
                          c.className,
                        )}
                      >
                        {c.cell(row)}
                      </Cell>
                    );
                  })}
                  {canEdit ? (
                    <td className="px-2 text-end whitespace-nowrap">
                      <Button
                        variant="ghost"
                        size="icon"
                        aria-label={`${t('settings.edit')} ${keyOf(row)}`}
                        onClick={() => open(structuredClone(row), false)}
                        data-testid={`${id}-edit`}
                      >
                        <Pencil aria-hidden="true" />
                      </Button>
                      <Button
                        variant="ghost"
                        size="icon"
                        aria-label={`${t('settings.delete')} ${keyOf(row)}`}
                        onClick={() => {
                          remove.reset();
                          setRemoving(row);
                        }}
                        data-testid={`${id}-delete`}
                      >
                        <Trash2 aria-hidden="true" />
                      </Button>
                    </td>
                  ) : null}
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </div>
      <SidePanel
        open={editing !== null}
        onOpenChange={(o) => !o && setEditing(null)}
        title={tc(editing?.isNew ? `settings.${id}.new` : `settings.${id}.editTitle`)}
      >
        {editing ? (
          <form
            className="flex flex-col gap-5"
            data-testid={`${id}-form`}
            onSubmit={(e) => {
              e.preventDefault();
              submit();
            }}
          >
            {renderForm ? (
              renderForm(
                editing.draft,
                (draft) => setEditing({ ...editing, draft }),
                editing.isNew,
                setValidity,
              )
            ) : fields ? (
              <RecordFields
                fields={typeof fields === 'function' ? fields(editing.draft) : fields}
                value={editing.draft}
                isNew={editing.isNew}
                onChange={(draft) =>
                  setEditing({ ...editing, draft: normalize ? normalize(draft, editing.draft) : draft })
                }
                onValidity={setValidity}
              />
            ) : null}
            {save.error ? (
              <p role="alert" className="text-small text-negative" data-testid="form-error">
                {errorMessage(t, save.error)}
              </p>
            ) : null}
            <Button type="submit" disabled={save.isPending || invalid.size > 0} data-testid="form-save">
              {t('settings.save')}
            </Button>
          </form>
        ) : null}
      </SidePanel>
      <ConfirmDialog
        open={removing !== null}
        title={t('settings.deleteTitle')}
        body={t('settings.deleteBody', { key: removing ? keyOf(removing) : '' })}
        confirmLabel={t('settings.delete')}
        cancelLabel={t('settings.cancel')}
        error={remove.error ? errorMessage(t, remove.error) : null}
        pending={remove.isPending}
        onCancel={() => setRemoving(null)}
        onConfirm={() =>
          removing && remove.mutate({ kind, key: keyOf(removing) }, { onSuccess: () => setRemoving(null) })
        }
      />
    </section>
  );
}
