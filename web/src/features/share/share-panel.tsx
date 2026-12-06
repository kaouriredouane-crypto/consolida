import { Loader2, X } from 'lucide-react';
import { useState } from 'react';
import { Button } from '@/components/ui/button';
import { ConfirmDialog } from '@/components/ui/confirm-dialog';
import { Field, Input } from '@/components/ui/field';
import { SegmentedControl } from '@/components/ui/segmented-control';
import { SidePanel } from '@/components/ui/side-panel';
import { useCodeT } from '@/lib/i18n-helpers';
import { useShareBasket } from './basket-store';
import { ShareChannelField, useShareChannels } from './share-channel';
import { ShareDoneView } from './share-done';
import type { ExpiryChoice } from './share-file';
import { useShareCreate, type ShareChoice } from './use-share-create';

/**
 * Creation of a share (PRD §12): a file with a code (channel 3), or a link
 * with a QR code and a PIN served on the local network (channel 1) or
 * through the Internet tunnel (channel 2, 24 hours at most, confirmed);
 * title, views, expiry and masking of names.
 */
export function SharePanel({ onClose }: { onClose: () => void }) {
  const { t, tc } = useCodeT();
  const remove = useShareBasket((s) => s.remove);
  const { items, busy, error, done, create } = useShareCreate();
  const { addresses, tunnelBlock } = useShareChannels();
  const [channel, setChannel] = useState<ShareChoice>('FILE');
  const [address, setAddress] = useState('');
  const [title, setTitle] = useState(() => items[0]?.label ?? '');
  const [choice, setChoice] = useState<ExpiryChoice>('24h');
  const [date, setDate] = useState('');
  const [mask, setMask] = useState(true);
  const [confirming, setConfirming] = useState(false);
  const lan = channel === 'LAN';
  const tunnel = channel === 'TUNNEL';
  const chosen = addresses.includes(address) ? address : (addresses[0] ?? '');
  const expiries = tunnel ? (['1h', '24h'] as const) : (['1h', '24h', '7d', 'date'] as const);
  const pickChannel = (c: ShareChoice) => {
    setChannel(c);
    // Through the Internet a share lasts 24 hours at most.
    if (c === 'TUNNEL' && choice !== '1h') setChoice('24h');
  };
  const submit = () => void create({ channel, title, choice, date, mask, address: chosen });

  return (
    <SidePanel
      open
      onOpenChange={(o) => (o ? undefined : onClose())}
      title={done ? tc(`share.done.${done.channel}.title`) : t('share.panelTitle')}
      description={done ? tc(`share.done.${done.channel}.body`) : t('share.panelBody')}
    >
      {done ? (
        <ShareDoneView done={done} onClose={onClose} />
      ) : (
        <form
          className="flex flex-col gap-5"
          data-testid="share-panel"
          onSubmit={(e) => {
            e.preventDefault();
            if (tunnel) setConfirming(true);
            else submit();
          }}
        >
          <ShareChannelField
            channel={channel}
            onChannel={pickChannel}
            address={chosen}
            onAddress={setAddress}
            addresses={addresses}
            tunnelBlock={tunnelBlock}
          />
          <Field label={t('share.fields.title')}>
            {({ id }) => (
              <Input
                id={id}
                value={title}
                maxLength={80}
                onChange={(e) => setTitle(e.target.value)}
                data-testid="share-title"
                required
              />
            )}
          </Field>
          <div className="flex flex-col gap-2">
            <p className="text-small font-medium text-text">
              {t('share.fields.views', { count: String(items.length) })}
            </p>
            <ul className="flex flex-col divide-y divide-border rounded-md border border-border">
              {items.map((i) => (
                <li
                  key={i.key}
                  className="flex items-center justify-between gap-3 px-3 py-2"
                  data-testid="share-item"
                >
                  <div className="min-w-0">
                    <p className="truncate text-small font-medium text-text">{i.label}</p>
                    <p className="truncate text-caption text-text-3">{i.detail}</p>
                  </div>
                  <Button
                    variant="ghost"
                    size="icon"
                    aria-label={t('share.remove', { title: i.label })}
                    onClick={() => remove(i.key)}
                  >
                    <X aria-hidden="true" />
                  </Button>
                </li>
              ))}
            </ul>
          </div>
          <div className="flex flex-col gap-2">
            <p className="text-small font-medium text-text">{t('share.fields.expiry')}</p>
            <SegmentedControl
              label={t('share.fields.expiry')}
              value={choice}
              onChange={setChoice}
              testId="share-expiry"
              options={expiries.map((v) => ({
                value: v,
                label: tc(`share.expiry.${v}`),
              }))}
            />
            {choice === 'date' ? (
              <Input
                type="date"
                value={date}
                onChange={(e) => setDate(e.target.value)}
                aria-label={t('share.expiry.date')}
                data-testid="share-date"
              />
            ) : null}
            <p className="text-caption text-text-3">
              {t(tunnel ? 'share.tunnel.expiryHint' : 'share.expiryHint')}
            </p>
          </div>
          <label className="flex items-start gap-2 text-small text-text-2">
            <input
              type="checkbox"
              className="mt-0.5 size-4 accent-[var(--accent)]"
              checked={mask}
              onChange={(e) => setMask(e.target.checked)}
              data-testid="share-mask"
            />
            <span>{t('export.mask')}</span>
          </label>
          <p className="rounded-md bg-surface-2 px-3 py-2 text-caption text-text-2">
            {tc(`share.notice.${channel}`)}
          </p>
          {error ? (
            <p role="alert" className="text-small text-negative" data-testid="share-error">
              {error}
            </p>
          ) : null}
          <Button
            type="submit"
            disabled={
              busy ||
              items.length === 0 ||
              !title.trim() ||
              (lan && !chosen) ||
              (tunnel && tunnelBlock !== null)
            }
            data-testid="share-submit"
          >
            {busy ? <Loader2 className="animate-spin" aria-hidden="true" /> : null}
            {busy ? t('share.creating') : tc(`share.submit.${channel}`)}
          </Button>
          <ConfirmDialog
            open={confirming}
            tone="primary"
            title={t('share.tunnel.confirmTitle')}
            body={t('share.tunnel.confirmBody')}
            confirmLabel={t('share.tunnel.confirm')}
            cancelLabel={t('settings.cancel')}
            onCancel={() => setConfirming(false)}
            onConfirm={() => {
              setConfirming(false);
              submit();
            }}
          />
        </form>
      )}
    </SidePanel>
  );
}
