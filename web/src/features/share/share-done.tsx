import { Link } from '@tanstack/react-router';
import { Globe, Laptop, ShieldAlert } from 'lucide-react';
import { Button } from '@/components/ui/button';
import { useCodeT } from '@/lib/i18n-helpers';
import { CopyButton, ShareCode, ShareSecret } from './share-code';
import { ShareQr } from './share-qr';
import type { ShareDone } from './use-share-create';

function Actions({ onClose }: { onClose: () => void }) {
  const { t } = useCodeT();
  return (
    <div className="flex flex-wrap gap-2">
      <Button asChild variant="secondary">
        <Link to="/shares" onClick={onClose}>
          {t('share.openList')}
        </Link>
      </Button>
      <Button onClick={onClose}>{t('common.close')}</Button>
    </div>
  );
}

/** What the author hands over once the share is created. */
export function ShareDoneView({ done, onClose }: { done: ShareDone; onClose: () => void }) {
  const { t, i18n } = useCodeT();
  const share = done.channel === 'FILE' ? done.result.share : done.link.share;
  const expires = t('share.expires', { date: new Date(share.expiresMs).toLocaleString(i18n.language) });

  if (done.channel === 'FILE') {
    return (
      <div className="flex flex-col gap-4" data-testid="share-done">
        <ShareCode code={done.result.code} />
        <p className="text-small text-text-2">{t('share.saved', { file: done.file })}</p>
        <p className="text-small text-text-2">{expires}</p>
        <Actions onClose={onClose} />
      </div>
    );
  }

  const { url, pin, qr } = done.link;
  const tunnel = done.channel === 'TUNNEL';
  return (
    <div className="flex flex-col gap-4" data-testid={tunnel ? 'share-tunnel-done' : 'share-lan-done'}>
      <div className="flex flex-col items-center gap-2">
        <ShareQr qr={qr} label={t('share.lan.qr')} />
        <p className="text-caption text-text-3">{t(tunnel ? 'share.tunnel.qrHint' : 'share.lan.qrHint')}</p>
      </div>
      <div className="flex flex-col gap-2">
        <p className="caption-label text-text-2">{t('share.lan.link')}</p>
        <div className="flex items-center gap-2">
          <output
            className="min-w-0 flex-1 truncate rounded-md border border-border bg-surface-2 px-3 py-2 font-mono text-caption text-text select-all"
            title={url}
            data-testid="share-url"
          >
            {url}
          </output>
          <CopyButton text={url} testId="share-url-copy" />
        </div>
      </div>
      <ShareSecret
        label={t('share.lan.pin')}
        value={pin}
        hint={t('share.lan.pinHint')}
        testId="share-pin"
        copyTestId="share-pin-copy"
      />
      <p className="text-small text-text-2">{expires}</p>
      <p className="flex items-start gap-2 rounded-md bg-surface-2 px-3 py-2 text-caption text-text-2">
        <Laptop className="mt-0.5 size-4 shrink-0" aria-hidden="true" />
        {t(tunnel ? 'share.tunnel.keepOpen' : 'share.lan.keepOpen')}
      </p>
      <p
        className="flex items-start gap-2 rounded-md bg-surface-2 px-3 py-2 text-caption text-text-2"
        data-testid={tunnel ? 'share-tunnel-limits' : undefined}
      >
        {tunnel ? (
          <Globe className="mt-0.5 size-4 shrink-0" aria-hidden="true" />
        ) : (
          <ShieldAlert className="mt-0.5 size-4 shrink-0" aria-hidden="true" />
        )}
        {t(tunnel ? 'share.tunnel.limits' : 'share.lan.firewall')}
      </p>
      <Actions onClose={onClose} />
    </div>
  );
}
