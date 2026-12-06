import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { Globe, Lock, ShieldCheck, Timer } from 'lucide-react';
import { useState } from 'react';
import type { ShareSettings } from '@/backend/generated/ShareSettings';
import { Button } from '@/components/ui/button';
import { Card, CardBody, CardHeader } from '@/components/ui/card';
import { ErrorState } from '@/components/ui/error-state';
import { Skeleton } from '@/components/ui/skeleton';
import { StatusChip } from '@/components/ui/status-chip';
import { useToasts } from '@/components/ui/toast';
import { errorMessage } from '@/lib/errors';
import { useCodeT } from '@/lib/i18n-helpers';
import { rpc } from '@/project/use-project';

const POINTS = [
  { key: 'encrypted', Icon: ShieldCheck },
  { key: 'cloudflare', Icon: Globe },
  { key: 'duration', Icon: Timer },
  { key: 'pc', Icon: Lock },
] as const;

/**
 * Share settings (v0.9.2): the Administrateur groupe enables the Internet
 * share once, after reading and accepting the warning (journaled).
 */
export function SharingSection() {
  const { t, i18n } = useCodeT();
  const queryClient = useQueryClient();
  const push = useToasts((s) => s.push);
  const [accepted, setAccepted] = useState(false);
  const settings = useQuery({
    queryKey: ['share-settings'],
    queryFn: () => rpc<ShareSettings>({ cmd: 'shareSettings' }),
  });
  const save = useMutation({
    mutationFn: (enabled: boolean) =>
      rpc<ShareSettings>({ cmd: 'shareSetTunnel', args: { enabled, warningAccepted: enabled && accepted } }),
    onSuccess: (data) => {
      queryClient.setQueryData(['share-settings'], data);
      setAccepted(false);
      push({
        text: t(data.tunnelEnabled ? 'settings.sharing.enabledToast' : 'settings.sharing.disabledToast'),
      });
    },
  });

  if (settings.isError) return <ErrorState onRetry={() => void settings.refetch()} />;
  if (!settings.data) return <Skeleton className="h-80 rounded-md" />;
  const s = settings.data;
  const when = s.tunnelChangedAt ? new Date(s.tunnelChangedAt).toLocaleString(i18n.language) : null;

  return (
    <Card aria-labelledby="sharing-tunnel" data-testid="section-sharing">
      <CardHeader
        titleId="sharing-tunnel"
        title={t('settings.sharing.tunnel')}
        subtitle={t('settings.sharing.tunnelHint')}
        action={
          <StatusChip tone={s.tunnelEnabled ? 'positive' : 'neutral'}>
            <span data-testid="sharing-status">
              {t(s.tunnelEnabled ? 'settings.sharing.on' : 'settings.sharing.off')}
            </span>
          </StatusChip>
        }
      />
      <CardBody className="flex flex-col gap-5">
        <ul className="grid grid-cols-1 gap-3 md:grid-cols-2" data-testid="sharing-warning">
          {POINTS.map(({ key, Icon }) => (
            <li key={key} className="flex items-start gap-3 rounded-md bg-surface-2 px-4 py-3">
              <Icon className="mt-0.5 size-4 shrink-0 text-text-2" aria-hidden="true" />
              <div className="flex flex-col gap-0.5">
                <p className="text-small font-medium text-text">
                  {t(`settings.sharing.points.${key}.title`)}
                </p>
                <p className="text-caption text-text-2">{t(`settings.sharing.points.${key}.body`)}</p>
              </div>
            </li>
          ))}
        </ul>
        {s.tunnelChangedBy && when ? (
          <p className="text-caption text-text-3" data-testid="sharing-changed">
            {t('settings.sharing.changed', { name: s.tunnelChangedBy, date: when })}
          </p>
        ) : null}
        {save.error ? (
          <p role="alert" className="text-small text-negative" data-testid="form-error">
            {errorMessage(t, save.error)}
          </p>
        ) : null}
        {!s.canManage ? (
          <p
            className="rounded-sm bg-surface-2 px-4 py-2.5 text-small text-text-2"
            data-testid="sharing-readonly"
          >
            {t('settings.sharing.adminOnly')}
          </p>
        ) : s.tunnelEnabled ? (
          <div className="flex justify-end">
            <Button
              variant="secondary"
              disabled={save.isPending}
              onClick={() => save.mutate(false)}
              data-testid="sharing-disable"
            >
              {t('settings.sharing.disable')}
            </Button>
          </div>
        ) : (
          <div className="flex flex-col gap-4 sm:flex-row sm:items-center sm:justify-between">
            <label className="flex items-start gap-2 text-small text-text-2">
              <input
                type="checkbox"
                className="mt-0.5 size-4 accent-[var(--accent)]"
                checked={accepted}
                onChange={(e) => setAccepted(e.target.checked)}
                data-testid="sharing-accept"
              />
              <span>{t('settings.sharing.accept')}</span>
            </label>
            <Button
              disabled={!accepted || save.isPending}
              onClick={() => save.mutate(true)}
              data-testid="sharing-enable"
            >
              {t('settings.sharing.enable')}
            </Button>
          </div>
        )}
      </CardBody>
    </Card>
  );
}
