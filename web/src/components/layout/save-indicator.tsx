import { useQuery } from '@tanstack/react-query';
import { Save, TriangleAlert } from 'lucide-react';
import { useEffect, useState } from 'react';
import { getBackend } from '@/backend';
import { Tooltip } from '@/components/ui/tooltip';
import { cn } from '@/lib/cn';
import { useCodeT } from '@/lib/i18n-helpers';
import { saveLabel, type SaveTone } from '@/lib/save-status';

const REFRESH_MS = 30_000;

const dots: Record<SaveTone, string> = {
  positive: 'bg-positive',
  accent: 'bg-accent',
  neutral: 'bg-text-3',
  warning: 'bg-warning',
};

/**
 * « Sauvegardé il y a 2 min » in the top bar (desktop application only):
 * age of the last backup copy, taken every 3 minutes when something
 * changed. Reading it never counts as activity (idle lock unchanged).
 */
export function SaveIndicator() {
  const { t, locale } = useCodeT();
  const [now, setNow] = useState(() => Date.now());
  const status = useQuery({
    queryKey: ['backup-status'],
    queryFn: async () => (await getBackend()).backupStatus(),
    refetchInterval: (q) => (q.state.status === 'error' ? false : REFRESH_MS),
    retry: false,
  });
  useEffect(() => {
    const id = window.setInterval(() => setNow(Date.now()), REFRESH_MS);
    return () => window.clearInterval(id);
  }, []);
  const data = status.data;
  if (!data) return null;
  const label = saveLabel(data, Math.floor(now / 1000));
  const text = t(`save.${label.key}`, { count: label.count });
  // Narrow bars show « 2 min » beside the icon; the full sentence from 1760 px.
  const short =
    label.key === 'none' || label.key === 'folderMissing'
      ? null
      : t(`save.short.${label.key}`, { count: label.count });
  const last =
    data.lastAt === null
      ? null
      : new Intl.DateTimeFormat(locale, { dateStyle: 'medium', timeStyle: 'short' }).format(
          new Date(data.lastAt * 1000),
        );
  const details = (
    <span className="block max-w-72 space-y-1 whitespace-normal">
      {last ? <span className="block font-medium">{t('save.lastAt', { date: last })}</span> : null}
      <span className="block">{t('save.explain')}</span>
      {data.pending ? <span className="block text-accent">{t('save.pending')}</span> : null}
      {data.folderAvailable ? null : <span className="block">{t('backups.unavailable')}</span>}
    </span>
  );
  const Icon = label.tone === 'warning' ? TriangleAlert : Save;
  return (
    <Tooltip content={details}>
      <span
        role="status"
        tabIndex={0}
        aria-label={text}
        data-testid="save-indicator"
        data-tone={label.tone}
        className={cn(
          'hidden h-8 shrink-0 items-center gap-1.5 rounded-sm px-2 text-small whitespace-nowrap text-text-2 sm:inline-flex',
          'focus-visible:outline-2 focus-visible:outline-accent',
          label.tone === 'warning' && 'text-warning-text',
        )}
      >
        <span className="relative inline-flex">
          <Icon className="size-4" aria-hidden="true" />
          <span
            aria-hidden="true"
            className={cn(
              'absolute -end-0.5 -bottom-0.5 size-1.5 rounded-full ring-2 ring-surface',
              dots[label.tone],
            )}
          />
        </span>
        {short ? (
          <span className="hidden max-[1759px]:lg:inline" aria-hidden="true">
            {short}
          </span>
        ) : null}
        <span className="hidden min-[1760px]:inline" aria-hidden="true">
          {text}
        </span>
      </span>
    </Tooltip>
  );
}
