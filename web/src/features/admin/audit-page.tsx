import { useMutation, useQuery } from '@tanstack/react-query';
import { ShieldAlert, ShieldCheck } from 'lucide-react';
import { useState } from 'react';
import type { AuditCheck } from '@/backend/generated/AuditCheck';
import type { AuditPage as Page } from '@/backend/generated/AuditPage';
import { Button } from '@/components/ui/button';
import { ErrorState } from '@/components/ui/error-state';
import { PageHeader } from '@/components/ui/page-header';
import { Skeleton } from '@/components/ui/skeleton';
import { formatInteger } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { rpc } from '@/project/use-project';

const PAGE = 25;

/** Hash-chained audit log with an integrity check (EX-SEC02). */
export function AuditPage() {
  const { t, tc, locale } = useCodeT();
  const [offset, setOffset] = useState(0);
  const page = useQuery({
    queryKey: ['audit', offset],
    queryFn: () => rpc<Page>({ cmd: 'auditPage', args: { offset, limit: PAGE } }),
  });
  const verify = useMutation({ mutationFn: () => rpc<AuditCheck>({ cmd: 'auditVerify' }) });
  const date = (iso: string) =>
    new Intl.DateTimeFormat(locale, { dateStyle: 'short', timeStyle: 'medium' }).format(new Date(iso));
  const action = (a: string) => {
    const label = tc(`audit.actions.${a}`);
    return label.startsWith('audit.') ? a : label;
  };
  const total = page.data?.total ?? 0;

  return (
    <div className="mx-auto flex max-w-[1280px] flex-col gap-6">
      <PageHeader
        breadcrumb={[t('nav.groups.admin'), t('nav.audit')]}
        title={t('audit.title')}
        subtitle={t('audit.subtitle')}
        actions={
          <Button
            variant="secondary"
            onClick={() => verify.mutate()}
            disabled={verify.isPending}
            data-testid="audit-verify"
          >
            <ShieldCheck aria-hidden="true" />
            {t('audit.verify')}
          </Button>
        }
      />
      {verify.data ? (
        <p
          role="status"
          data-testid="audit-result"
          className={`flex items-center gap-2 rounded-md px-4 py-3 text-body ${verify.data.intact ? 'bg-positive/10 text-positive-text' : 'bg-negative/10 text-negative-text'}`}
        >
          {verify.data.intact ? (
            <ShieldCheck className="size-5" aria-hidden="true" />
          ) : (
            <ShieldAlert className="size-5" aria-hidden="true" />
          )}
          {verify.data.intact
            ? t('audit.intact', { count: formatInteger(verify.data.entries) })
            : t('audit.broken', { seq: String(verify.data.firstBreak ?? '?') })}
        </p>
      ) : null}
      {page.isError ? <ErrorState onRetry={() => void page.refetch()} /> : null}
      {!page.data && !page.isError ? <Skeleton className="h-96 rounded-md" /> : null}
      {page.data ? (
        <div
          tabIndex={0}
          className="scroll-region overflow-x-auto rounded-md border border-border bg-surface shadow-card"
        >
          <table className="w-full min-w-[820px] text-small" data-testid="audit-table">
            <thead>
              <tr className="border-b border-border text-text-3">
                {['seq', 'date', 'user', 'action', 'object', 'hash'].map((c) => (
                  <th
                    key={c}
                    scope="col"
                    className={`caption-label px-4 py-3 ${c === 'seq' ? 'text-end' : 'text-start'}`}
                  >
                    {tc(`audit.${c}`)}
                  </th>
                ))}
              </tr>
            </thead>
            <tbody>
              {page.data.entries.map((e) => (
                <tr
                  key={e.seq}
                  className="h-[var(--row-height)] border-b border-border last:border-0 hover:bg-surface-2"
                >
                  <td className="px-4 text-end text-text-3 tabular">{e.seq}</td>
                  <td className="px-4 whitespace-nowrap tabular">{date(e.ts)}</td>
                  <td className="px-4 font-mono">{e.user || '—'}</td>
                  <td className={`px-4 ${e.action === 'DENIED' ? 'text-negative' : ''}`}>
                    {action(e.action)}
                  </td>
                  <td className="px-4 text-text-2">
                    {e.objectType} · {e.objectId}
                  </td>
                  <td className="px-4 font-mono text-caption text-text-3" title={e.hash}>
                    {e.hash.slice(0, 12)}…
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
          <div className="flex items-center justify-between gap-3 border-t border-border px-4 py-2.5 text-small text-text-2">
            <span className="tabular">
              {t('audit.page', {
                from: String(Math.min(offset + 1, total)),
                to: String(Math.min(offset + PAGE, total)),
                total: String(total),
              })}
            </span>
            <span className="flex gap-2">
              <Button
                variant="secondary"
                size="sm"
                disabled={offset === 0}
                onClick={() => setOffset((o) => Math.max(0, o - PAGE))}
              >
                {t('audit.previous')}
              </Button>
              <Button
                variant="secondary"
                size="sm"
                disabled={offset + PAGE >= total}
                onClick={() => setOffset((o) => o + PAGE)}
              >
                {t('audit.next')}
              </Button>
            </span>
          </div>
        </div>
      ) : null}
    </div>
  );
}
