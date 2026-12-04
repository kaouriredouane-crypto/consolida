import { Pencil, Trash2 } from 'lucide-react';
import { useState } from 'react';
import type { SavedView } from '@/backend/generated/SavedView';
import { Button } from '@/components/ui/button';
import { ConfirmDialog } from '@/components/ui/confirm-dialog';
import { Field, Input } from '@/components/ui/field';
import { FormDialog } from '@/components/ui/form-dialog';
import { useToasts } from '@/components/ui/toast';
import { useDeleteView, useSavedViews, useSaveView } from '@/features/dashboard/use-analytics';
import { cn } from '@/lib/cn';
import { errorMessage } from '@/lib/errors';
import { useCodeT } from '@/lib/i18n-helpers';
import { useProjectStatus } from '@/project/use-project';
import { toSearch, useFilters } from '@/stores/filters';
import type { ViewSpec } from '@/backend/generated/ViewSpec';

interface Props {
  spec: ViewSpec;
  current: string | null;
  onOpen: (view: SavedView) => void;
  onSaved: (view: SavedView) => void;
  onDeleted: (id: string) => void;
}

type Dialog =
  { kind: 'new' } | { kind: 'rename'; view: SavedView } | { kind: 'delete'; view: SavedView } | null;

/** Saved views: open, save (new, update, rename) and delete, journalled by the core. */
export function SavedViews({ spec, current, onOpen, onSaved, onDeleted }: Props) {
  const { t, i18n } = useCodeT();
  const session = useProjectStatus().data?.session ?? null;
  const views = useSavedViews();
  const save = useSaveView();
  const remove = useDeleteView();
  const push = useToasts((s) => s.push);
  const [dialog, setDialog] = useState<Dialog>(null);
  const [name, setName] = useState('');
  const canSave = session !== null && session.role !== 'AUDITOR';
  const owns = (v: SavedView) =>
    session !== null && (v.author === session.login || session.role === 'GROUP_ADMIN');
  const active = views.data?.find((v) => v.id === current) ?? null;
  const filters = () => toSearch(useFilters.getState());

  const submit = (
    id: string | null,
    viewName: string,
    viewSpec: ViewSpec,
    viewFilters: Record<string, string>,
  ) =>
    save.mutate(
      { id, name: viewName, spec: viewSpec, filters: viewFilters },
      {
        onSuccess: (v) => {
          setDialog(null);
          push({ text: t('views.savedToast', { name: v.name }) });
          onSaved(v);
        },
      },
    );
  const close = () => {
    setDialog(null);
    save.reset();
    remove.reset();
  };
  const date = (iso: string) => new Date(iso).toLocaleDateString(i18n.language === 'en' ? 'en-GB' : 'fr-FR');

  return (
    <section
      className="flex flex-col gap-3 rounded-md border border-border bg-surface p-4 shadow-card sm:p-5"
      aria-labelledby="views-saved-title"
      data-testid="views-saved"
    >
      <div className="flex flex-wrap items-center justify-between gap-2">
        <h2 id="views-saved-title" className="text-h3 font-semibold text-text">
          {t('views.saved')}
        </h2>
        {canSave ? (
          <div className="flex flex-wrap gap-2">
            {active && owns(active) ? (
              <Button
                variant="secondary"
                size="sm"
                disabled={save.isPending}
                onClick={() => submit(active.id, active.name, spec, filters())}
                data-testid="views-update"
              >
                {t('views.update')}
              </Button>
            ) : null}
            <Button
              size="sm"
              onClick={() => {
                setName('');
                setDialog({ kind: 'new' });
              }}
              data-testid="views-save"
            >
              {active ? t('views.saveAs') : t('views.save')}
            </Button>
          </div>
        ) : null}
      </div>
      {!canSave ? (
        <p className="text-small text-text-3" data-testid="views-readonly">
          {t('views.readOnly')}
        </p>
      ) : null}
      {views.data && views.data.length === 0 ? (
        <p className="text-small text-text-3" data-testid="views-saved-none">
          {t('views.savedNone')}
        </p>
      ) : null}
      <ul className="flex flex-col divide-y divide-border">
        {(views.data ?? []).map((v) => (
          <li
            key={v.id}
            className="flex items-center gap-2 py-2"
            data-testid="views-saved-item"
            data-id={v.id}
          >
            <button
              type="button"
              onClick={() => onOpen(v)}
              aria-current={v.id === current || undefined}
              className={cn(
                'min-w-0 flex-1 rounded-sm px-2 py-1 text-start hover:bg-surface-2 focus-visible:outline-2 focus-visible:outline-accent',
                v.id === current && 'bg-accent-soft',
              )}
            >
              <span className="block truncate font-medium text-text">{v.name}</span>
              <span className="block truncate text-caption text-text-3">
                {t('views.byAuthor', { name: v.authorName, date: date(v.updatedAt) })}
              </span>
            </button>
            {owns(v) ? (
              <>
                <Button
                  variant="ghost"
                  size="icon"
                  aria-label={`${t('views.rename')} · ${v.name}`}
                  onClick={() => {
                    setName(v.name);
                    setDialog({ kind: 'rename', view: v });
                  }}
                >
                  <Pencil className="size-4" aria-hidden="true" />
                </Button>
                <Button
                  variant="ghost"
                  size="icon"
                  aria-label={`${t('views.delete')} · ${v.name}`}
                  onClick={() => setDialog({ kind: 'delete', view: v })}
                  data-testid="views-delete"
                >
                  <Trash2 className="size-4" aria-hidden="true" />
                </Button>
              </>
            ) : null}
          </li>
        ))}
      </ul>
      <FormDialog
        open={dialog?.kind === 'new' || dialog?.kind === 'rename'}
        title={dialog?.kind === 'rename' ? t('views.rename') : t('views.save')}
        body={t('views.measure')}
        submitLabel={dialog?.kind === 'rename' ? t('views.rename') : t('views.save')}
        cancelLabel={t('settings.cancel')}
        canSubmit={name.trim().length > 0}
        pending={save.isPending}
        error={save.isError ? errorMessage(t, save.error) : null}
        testId="views-save-dialog"
        onCancel={close}
        onSubmit={() =>
          dialog?.kind === 'rename'
            ? submit(dialog.view.id, name, dialog.view.spec, dialog.view.filters)
            : submit(null, name, spec, filters())
        }
      >
        <Field label={t('views.name')}>
          {({ id }) => (
            <Input
              id={id}
              value={name}
              maxLength={60}
              placeholder={t('views.namePlaceholder')}
              onChange={(e) => setName(e.target.value)}
              data-testid="views-name"
              autoFocus
            />
          )}
        </Field>
      </FormDialog>
      <ConfirmDialog
        open={dialog?.kind === 'delete'}
        title={t('views.delete')}
        body={dialog?.kind === 'delete' ? t('views.confirmDelete', { name: dialog.view.name }) : ''}
        confirmLabel={t('views.delete')}
        cancelLabel={t('settings.cancel')}
        pending={remove.isPending}
        error={remove.isError ? errorMessage(t, remove.error) : null}
        onCancel={close}
        onConfirm={() => {
          if (dialog?.kind !== 'delete') return;
          const v = dialog.view;
          remove.mutate(v.id, {
            onSuccess: () => {
              setDialog(null);
              push({ text: t('views.deletedToast', { name: v.name }) });
              onDeleted(v.id);
            },
          });
        }}
      />
    </section>
  );
}
