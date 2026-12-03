import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { Bookmark, Trash2 } from 'lucide-react';
import { useState } from 'react';
import type { ImportProfile } from '@/backend/generated/ImportProfile';
import { Button } from '@/components/ui/button';
import { ConfirmDialog } from '@/components/ui/confirm-dialog';
import { EmptyState } from '@/components/ui/empty-state';
import { ErrorState } from '@/components/ui/error-state';
import { Skeleton } from '@/components/ui/skeleton';
import { StatusChip } from '@/components/ui/status-chip';
import { useToasts } from '@/components/ui/toast';
import { errorMessage } from '@/lib/errors';
import { formatPeriod } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { rpc, useCan } from '@/project/use-project';
import { PROFILES_KEY } from '../wizard/use-import';

/** Saved import profiles (EX-I11): what each one fixes, and deletion. */
export function ImportProfiles() {
  const { t, tc, locale } = useCodeT();
  const canEdit = useCan('EDIT_DATA');
  const client = useQueryClient();
  const push = useToasts((s) => s.push);
  const profiles = useQuery({
    queryKey: PROFILES_KEY,
    queryFn: () => rpc<ImportProfile[]>({ cmd: 'listImportProfiles' }),
  });
  const remove = useMutation({
    mutationFn: (name: string) => rpc<null>({ cmd: 'deleteImportProfile', args: { name } }),
    onSuccess: () => void client.invalidateQueries({ queryKey: PROFILES_KEY }),
  });
  const [toDelete, setToDelete] = useState<ImportProfile | null>(null);

  if (profiles.isError) return <ErrorState onRetry={() => void profiles.refetch()} />;
  if (!profiles.data) return <Skeleton className="h-48 rounded-md" />;
  return (
    <div className="rounded-lg border border-border bg-surface shadow-card">
      {profiles.data.length === 0 ? (
        <EmptyState title={t('import.profiles.emptyTitle')} body={t('import.profiles.emptyBody')} />
      ) : (
        <ul className="divide-y divide-border" data-testid="import-profiles">
          {profiles.data.map((p) => (
            <li key={p.name} className="flex flex-wrap items-center justify-between gap-3 px-5 py-4">
              <div className="min-w-0">
                <p className="flex items-center gap-2 font-medium">
                  <Bookmark className="size-4 shrink-0 text-accent" aria-hidden="true" />
                  <span className="truncate">{p.name}</span>
                  <StatusChip tone="neutral">{tc(`import.kinds.${p.config.target}.title`)}</StatusChip>
                </p>
                <p className="mt-1 text-caption text-text-2">
                  {t('import.profiles.summary', {
                    columns: String(p.config.columns.filter((c) => c.field !== 'IGNORE').length),
                    start: formatPeriod(p.config.startPeriod, locale, 'short'),
                    entity: p.config.entity ?? t('import.profiles.fromFile'),
                    version: p.config.version ?? t('import.profiles.fromFile'),
                  })}
                </p>
                <p className="text-caption text-text-3">
                  {p.createdBy} · {new Date(p.createdAt).toLocaleDateString(locale)}
                </p>
              </div>
              {canEdit ? (
                <Button
                  variant="ghost"
                  size="icon"
                  aria-label={t('import.profiles.delete', { name: p.name })}
                  onClick={() => {
                    remove.reset();
                    setToDelete(p);
                  }}
                  data-testid={`import-profile-delete-${p.name}`}
                >
                  <Trash2 aria-hidden="true" />
                </Button>
              ) : null}
            </li>
          ))}
        </ul>
      )}
      <ConfirmDialog
        open={toDelete !== null}
        title={t('import.profiles.deleteTitle', { name: toDelete?.name ?? '' })}
        body={t('import.profiles.deleteBody')}
        confirmLabel={t('import.profiles.deleteConfirm')}
        cancelLabel={t('settings.cancel')}
        pending={remove.isPending}
        error={remove.isError ? errorMessage(t, remove.error) : null}
        onCancel={() => setToDelete(null)}
        onConfirm={() => {
          if (!toDelete) return;
          remove.mutate(toDelete.name, {
            onSuccess: () => {
              push({ text: t('import.profiles.deleted', { name: toDelete.name }) });
              setToDelete(null);
            },
          });
        }}
      />
    </div>
  );
}
