import * as Dialog from '@radix-ui/react-dialog';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { Archive, FolderOpen, History, Laptop, TriangleAlert } from 'lucide-react';
import { useState } from 'react';
import { getBackend } from '@/backend';
import type { BackupFile } from '@/backend';
import { Button } from '@/components/ui/button';
import { EmptyState } from '@/components/ui/empty-state';
import { Input } from '@/components/ui/field';
import { PageHeader } from '@/components/ui/page-header';
import { Skeleton } from '@/components/ui/skeleton';
import { StatusChip } from '@/components/ui/status-chip';
import { useToasts } from '@/components/ui/toast';
import { errorMessage } from '@/lib/errors';
import { formatInteger } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { STATUS_KEY } from '@/project/use-project';

/** Backups (PRD §13.2): named backups, list, restore, folder. */
export function BackupsPage() {
  const { t, locale } = useCodeT();
  const client = useQueryClient();
  const push = useToasts((s) => s.push);
  const backend = useQuery({ queryKey: ['backend'], queryFn: getBackend, staleTime: Infinity }).data;
  const list = useQuery({
    queryKey: ['backups'],
    queryFn: async () => (await getBackend()).backupList(),
    enabled: Boolean(backend?.hasFiles),
  });
  const [name, setName] = useState('');
  const [restoring, setRestoring] = useState<BackupFile | null>(null);
  const create = useMutation({
    mutationFn: async () => (await getBackend()).backupNow(name),
    onSuccess: (b) => {
      setName('');
      push({ text: t('backups.done', { name: b.name }) });
      void client.invalidateQueries({ queryKey: ['backups'] });
    },
  });
  const folder = useMutation({
    mutationFn: async () => (await getBackend()).chooseBackupFolder(),
    onSuccess: () => void client.invalidateQueries({ queryKey: ['backups'] }),
  });
  const restore = useMutation({
    mutationFn: async (id: string) => (await getBackend()).backupRestore(id),
    onSuccess: (status) => client.setQueryData(STATUS_KEY, status),
  });
  const date = (s: number) =>
    new Intl.DateTimeFormat(locale, { dateStyle: 'medium', timeStyle: 'short' }).format(new Date(s * 1000));

  const header = (
    <PageHeader
      breadcrumb={[t('nav.groups.admin'), t('nav.backups')]}
      title={t('backups.title')}
      subtitle={t('backups.subtitle')}
    />
  );
  if (backend && !backend.hasFiles) {
    return (
      <div className="mx-auto flex max-w-[1280px] flex-col gap-6">
        {header}
        <div
          className="rounded-md border border-border bg-surface shadow-card"
          data-testid="backups-desktop-only"
        >
          <EmptyState
            title={t('backups.desktopTitle')}
            body={t('backups.desktopBody')}
            action={<Laptop className="size-6 text-text-3" aria-hidden="true" />}
          />
        </div>
      </div>
    );
  }
  return (
    <div className="mx-auto flex max-w-[1280px] flex-col gap-6">
      {header}
      <section className="grid gap-4 rounded-md border border-border bg-surface p-5 shadow-card lg:grid-cols-2">
        <div>
          <p className="caption-label text-text-3">{t('backups.folder')}</p>
          <p className="mt-1 truncate font-mono text-small">{list.data?.folder ?? '…'}</p>
          {list.data && !list.data.folderAvailable ? (
            <p className="mt-2 flex items-center gap-2 text-small text-warning-text">
              <TriangleAlert className="size-4" aria-hidden="true" />
              {t('backups.unavailable')}
            </p>
          ) : null}
          <Button variant="secondary" size="sm" className="mt-3" onClick={() => folder.mutate()}>
            <FolderOpen aria-hidden="true" />
            {t('backups.change')}
          </Button>
        </div>
        <form
          className="flex flex-col gap-2"
          onSubmit={(e) => {
            e.preventDefault();
            create.mutate();
          }}
        >
          <label htmlFor="backup-name" className="text-small font-medium">
            {t('backups.now')}
          </label>
          <div className="flex gap-2">
            <Input
              id="backup-name"
              value={name}
              maxLength={80}
              placeholder={t('backups.namePlaceholder')}
              onChange={(e) => setName(e.target.value)}
            />
            <Button type="submit" disabled={!name.trim() || create.isPending}>
              <Archive aria-hidden="true" />
              {t('backups.create')}
            </Button>
          </div>
          {create.error ? <p className="text-small text-negative">{errorMessage(t, create.error)}</p> : null}
        </form>
      </section>
      {!list.data ? <Skeleton className="h-64 rounded-md" /> : null}
      {list.data && list.data.backups.length === 0 ? (
        <div className="rounded-md border border-border bg-surface shadow-card">
          <EmptyState title={t('backups.emptyTitle')} body={t('backups.emptyBody')} />
        </div>
      ) : null}
      {list.data && list.data.backups.length > 0 ? (
        <div
          tabIndex={0}
          className="scroll-region overflow-x-auto rounded-md border border-border bg-surface shadow-card"
        >
          <table className="w-full min-w-[640px] text-body">
            <thead>
              <tr className="border-b border-border text-text-3">
                <th className="caption-label px-5 py-3 text-start">{t('backups.date')}</th>
                <th className="caption-label px-5 py-3 text-start">{t('backups.type')}</th>
                <th className="caption-label px-5 py-3 text-start">{t('backups.name')}</th>
                <th className="caption-label px-5 py-3 text-end">{t('backups.size')}</th>
                <th />
              </tr>
            </thead>
            <tbody>
              {list.data.backups.map((b) => (
                <tr key={b.id} className="h-[var(--row-height)] border-b border-border last:border-0">
                  <td className="px-5 tabular">{date(b.createdAt)}</td>
                  <td className="px-5">
                    <StatusChip tone={b.manual ? 'accent' : 'neutral'}>
                      {b.manual ? t('backups.manual') : t('backups.auto')}
                    </StatusChip>
                  </td>
                  <td className="px-5">{b.name || '—'}</td>
                  <td className="px-5 text-end text-text-2 tabular">
                    {t('backups.kb', { value: formatInteger(Math.ceil(b.size / 1024)) })}
                  </td>
                  <td className="px-3 text-end">
                    <Button variant="ghost" size="sm" onClick={() => setRestoring(b)}>
                      <History aria-hidden="true" />
                      {t('backups.restore')}
                    </Button>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      ) : null}
      <p className="text-caption text-text-3">{t('backups.rotation')}</p>
      <Dialog.Root open={restoring !== null} onOpenChange={(o) => !o && setRestoring(null)}>
        <Dialog.Portal>
          <Dialog.Overlay className="fixed inset-0 z-50 bg-overlay" />
          <Dialog.Content className="fixed start-1/2 top-1/3 z-50 w-[calc(100%-2rem)] max-w-md -translate-x-1/2 rounded-lg border border-border bg-surface p-6 shadow-float">
            <Dialog.Title className="text-h2 font-semibold">{t('backups.restoreTitle')}</Dialog.Title>
            <Dialog.Description className="mt-2 text-body text-text-2">
              {t('backups.restoreBody')}
            </Dialog.Description>
            {restore.error ? (
              <p className="mt-3 text-small text-negative">{errorMessage(t, restore.error)}</p>
            ) : null}
            <div className="mt-6 flex justify-end gap-2">
              <Dialog.Close asChild>
                <Button variant="secondary">{t('backups.cancel')}</Button>
              </Dialog.Close>
              <Button
                variant="destructive"
                disabled={restore.isPending}
                onClick={() => restoring && restore.mutate(restoring.id)}
              >
                {t('backups.confirm')}
              </Button>
            </div>
          </Dialog.Content>
        </Dialog.Portal>
      </Dialog.Root>
    </div>
  );
}
