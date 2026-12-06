import { useQuery } from '@tanstack/react-query';
import { Link } from '@tanstack/react-router';
import { FileLock2 } from 'lucide-react';
import { useState } from 'react';
import { getBackend } from '@/backend';
import type { ShareStatus } from '@/backend/generated/ShareStatus';
import type { ShareView } from '@/backend/generated/ShareView';
import { Button } from '@/components/ui/button';
import { EmptyState } from '@/components/ui/empty-state';
import { ErrorState } from '@/components/ui/error-state';
import { PageHeader } from '@/components/ui/page-header';
import { Skeleton } from '@/components/ui/skeleton';
import { StatusChip, type Tone } from '@/components/ui/status-chip';
import { useCodeT } from '@/lib/i18n-helpers';
import { ShareAccesses } from './share-accesses';
import { ShareActions } from './share-actions';

const TONE: Record<ShareStatus, Tone> = {
  ACTIVE: 'positive',
  BLOCKED: 'warning',
  EXPIRED: 'neutral',
  REVOKED: 'negative',
  STOPPED: 'neutral',
};
/** A blocked share and new accesses show up without reloading the page. */
const REFRESH_MS = 10_000;

/**
 * « Partages actifs » (PRD §12): every share of the project, newest first
 * (the user's own for an entity controller). A file already handed over
 * cannot be revoked; it closes itself at its expiry. A Wi-Fi share is
 * revoked or unblocked here, and its access log opened.
 */
export function SharesPage() {
  const { t, tc, locale } = useCodeT();
  const shares = useQuery({
    queryKey: ['shares'],
    queryFn: async (): Promise<ShareView[]> => (await getBackend()).listShares(),
    refetchInterval: REFRESH_MS,
  });
  const [log, setLog] = useState<string | null>(null);
  const logged = shares.data?.find((v) => v.share.id === log)?.share;
  const date = (ms: number) =>
    new Intl.DateTimeFormat(locale, { dateStyle: 'short', timeStyle: 'short' }).format(ms);
  const rows = shares.data ?? [];

  return (
    <div className="mx-auto flex max-w-[1280px] flex-col gap-6">
      <PageHeader
        breadcrumb={[t('nav.groups.business'), t('nav.share')]}
        title={t('shares.title')}
        subtitle={t('shares.subtitle')}
      />
      <p className="flex items-start gap-2 rounded-md bg-surface-2 px-4 py-3 text-small text-text-2">
        <FileLock2 className="mt-0.5 size-4 shrink-0" aria-hidden="true" />
        {t('shares.fileNote')}
      </p>
      {shares.isError ? <ErrorState onRetry={() => void shares.refetch()} /> : null}
      {shares.isPending ? <Skeleton className="h-64 rounded-md" /> : null}
      {shares.data && rows.length === 0 ? (
        <div className="rounded-md border border-border bg-surface shadow-card" data-testid="shares-empty">
          <EmptyState
            title={t('shares.emptyTitle')}
            body={t('shares.emptyBody')}
            action={
              <Button asChild>
                <Link to="/">{t('shares.emptyAction')}</Link>
              </Button>
            }
          />
        </div>
      ) : null}
      {rows.length ? (
        <>
          {rows.some((v) => v.status === 'STOPPED') ? (
            <p className="text-caption text-text-3" data-testid="shares-stopped">
              {t('shares.stoppedNote')}
            </p>
          ) : null}
          <div className="hidden overflow-x-auto rounded-md border border-border bg-surface shadow-card md:block">
            <table className="w-full text-small" data-testid="shares-table">
              <thead>
                <tr className="border-b border-border text-text-3">
                  {['title', 'channel', 'views', 'created', 'expires', 'status', 'actions'].map((c) => (
                    <th key={c} scope="col" className="caption-label px-4 py-3 text-start">
                      {tc(`shares.columns.${c}`)}
                    </th>
                  ))}
                </tr>
              </thead>
              <tbody>
                {rows.map((view) => {
                  const { share, status } = view;
                  return (
                    <tr
                      key={share.id}
                      className="h-[var(--row-height)] border-b border-border last:border-0"
                      data-testid="shares-row"
                    >
                      <td className="min-w-40 px-4 py-2">
                        <p className="font-medium text-text">{share.title}</p>
                        <p className="text-caption text-text-3">{share.authorName}</p>
                      </td>
                      <td className="px-4 whitespace-nowrap text-text-2">
                        {tc(`shares.channel.${share.channel}`)}
                      </td>
                      <td className="px-4 tabular">{share.views}</td>
                      <td className="px-4 whitespace-nowrap tabular">{date(share.createdMs)}</td>
                      <td className="px-4 whitespace-nowrap tabular">{date(share.expiresMs)}</td>
                      <td className="px-4">
                        <StatusChip tone={TONE[status]}>{tc(`shares.status.${status}`)}</StatusChip>
                      </td>
                      <td className="px-4">
                        <ShareActions view={view} onAccesses={() => setLog(share.id)} />
                      </td>
                    </tr>
                  );
                })}
              </tbody>
            </table>
          </div>
          <ul className="flex flex-col gap-3 md:hidden" data-testid="shares-cards">
            {rows.map((view) => {
              const { share, status } = view;
              return (
                <li
                  key={share.id}
                  className="flex flex-col gap-1 rounded-md border border-border bg-surface p-4 shadow-card"
                >
                  <div className="flex items-start justify-between gap-3">
                    <p className="font-medium text-text">{share.title}</p>
                    <StatusChip tone={TONE[status]}>{tc(`shares.status.${status}`)}</StatusChip>
                  </div>
                  <p className="text-caption text-text-2">
                    {tc(`shares.channel.${share.channel}`)} ·{' '}
                    {t('shares.viewsCount', { count: String(share.views) })} · {share.authorName}
                  </p>
                  <p className="text-caption text-text-3 tabular">
                    {t('shares.until', { date: date(share.expiresMs) })}
                  </p>
                  <ShareActions view={view} onAccesses={() => setLog(share.id)} />
                </li>
              );
            })}
          </ul>
        </>
      ) : null}
      {logged ? <ShareAccesses share={logged} onClose={() => setLog(null)} /> : null}
    </div>
  );
}
