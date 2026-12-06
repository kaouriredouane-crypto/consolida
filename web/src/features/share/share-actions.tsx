import { useMutation, useQueryClient } from '@tanstack/react-query';
import { Ban, History, LockOpen } from 'lucide-react';
import { useState } from 'react';
import type { ShareView } from '@/backend/generated/ShareView';
import { Button } from '@/components/ui/button';
import { ConfirmDialog } from '@/components/ui/confirm-dialog';
import { useToasts } from '@/components/ui/toast';
import { errorMessage } from '@/lib/errors';
import { useCodeT } from '@/lib/i18n-helpers';
import { rpc } from '@/project/use-project';

/**
 * Actions on one share of « Partages actifs »: a Wi-Fi share is revoked
 * (with a confirmation) or unblocked after too many wrong PINs; its access
 * log opens in a side panel. A file has no action: it cannot be revoked.
 */
export function ShareActions({ view, onAccesses }: { view: ShareView; onAccesses: () => void }) {
  const { t } = useCodeT();
  const client = useQueryClient();
  const push = useToasts((s) => s.push);
  const [confirm, setConfirm] = useState(false);
  const { share, status } = view;
  const refresh = () => void client.invalidateQueries({ queryKey: ['shares'] });
  const revoke = useMutation({
    mutationFn: () => rpc<null>({ cmd: 'shareRevoke', args: { id: share.id } }),
    onSuccess: () => {
      setConfirm(false);
      push({ text: t('shares.revoke.done') });
      refresh();
    },
  });
  const unblock = useMutation({
    mutationFn: () => rpc<null>({ cmd: 'shareUnblock', args: { id: share.id } }),
    onSuccess: () => {
      push({ text: t('shares.unblocked') });
      refresh();
    },
    onError: (e) => push({ text: errorMessage(t, e) }),
  });
  if (share.channel === 'FILE') return null;
  const live = status === 'ACTIVE' || status === 'BLOCKED';

  return (
    <div className="flex flex-wrap items-center gap-1 md:flex-nowrap">
      {status === 'BLOCKED' ? (
        <Button
          size="sm"
          variant="secondary"
          disabled={unblock.isPending}
          onClick={() => unblock.mutate()}
          data-testid="share-unblock"
        >
          <LockOpen aria-hidden="true" />
          {t('shares.actions.unblock')}
        </Button>
      ) : null}
      {live ? (
        <Button size="sm" variant="ghost" onClick={() => setConfirm(true)} data-testid="share-revoke">
          <Ban aria-hidden="true" />
          {t('shares.actions.revoke')}
        </Button>
      ) : null}
      <Button
        size="sm"
        variant="ghost"
        onClick={onAccesses}
        aria-label={`${t('shares.actions.accesses')} — ${share.title}`}
        title={t('shares.accesses.count', { count: String(share.accesses.length) })}
        data-testid="share-accesses"
      >
        <History aria-hidden="true" />
        <span className="tabular">{share.accesses.length}</span>
      </Button>
      <ConfirmDialog
        open={confirm}
        title={t('shares.revoke.title')}
        body={t('shares.revoke.body', { title: share.title })}
        confirmLabel={t('shares.revoke.confirm')}
        cancelLabel={t('settings.cancel')}
        error={revoke.error ? errorMessage(t, revoke.error) : null}
        pending={revoke.isPending}
        onConfirm={() => revoke.mutate()}
        onCancel={() => setConfirm(false)}
      />
    </div>
  );
}
