import { useQuery } from '@tanstack/react-query';
import { Loader2, X } from 'lucide-react';
import { useState } from 'react';
import { getBackend } from '@/backend';
import { Button } from '@/components/ui/button';
import { Field, Input, Select } from '@/components/ui/field';
import { SegmentedControl } from '@/components/ui/segmented-control';
import { SidePanel } from '@/components/ui/side-panel';
import { useCodeT } from '@/lib/i18n-helpers';
import { useShareBasket } from './basket-store';
import { ShareDoneView } from './share-done';
import type { ExpiryChoice } from './share-file';
import { useShareCreate, type ShareChoice } from './use-share-create';

/**
 * Creation of a share (PRD §12): a file with a code (channel 3), or a link
 * served on the local network with a QR code and a PIN (channel 1, desktop
 * only); title, views, expiry and masking of names.
 */
export function SharePanel({ onClose }: { onClose: () => void }) {
  const { t, tc } = useCodeT();
  const remove = useShareBasket((s) => s.remove);
  const { items, busy, error, done, create } = useShareCreate();
  const network = useQuery({
    queryKey: ['share-network'],
    queryFn: async () => (await getBackend()).shareNetwork(),
  });
  const addresses = network.data?.addresses ?? [];
  const [channel, setChannel] = useState<ShareChoice>('FILE');
  const [address, setAddress] = useState('');
  const [title, setTitle] = useState(() => items[0]?.label ?? '');
  const [choice, setChoice] = useState<ExpiryChoice>('24h');
  const [date, setDate] = useState('');
  const [mask, setMask] = useState(true);
  const lan = channel === 'LAN';
  const chosen = addresses.includes(address) ? address : (addresses[0] ?? '');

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
            void create({ channel, title, choice, date, mask, address: chosen });
          }}
        >
          <div className="flex flex-col gap-2">
            <p className="text-small font-medium text-text">{t('share.fields.channel')}</p>
            <SegmentedControl
              label={t('share.fields.channel')}
              value={channel}
              onChange={setChannel}
              testId="share-channel"
              options={(['FILE', 'LAN'] as const).map((v) => ({
                value: v,
                label: tc(`share.channel.${v}`),
                disabled: v === 'LAN' && addresses.length === 0,
              }))}
            />
            <p className="text-caption text-text-3" data-testid="share-channel-hint">
              {addresses.length === 0 ? t('share.lan.unavailable') : tc(`share.channelHint.${channel}`)}
            </p>
            {lan && addresses.length > 1 ? (
              <Field label={t('share.fields.address')}>
                {({ id }) => (
                  <Select
                    id={id}
                    value={chosen}
                    onChange={(e) => setAddress(e.target.value)}
                    data-testid="share-address"
                  >
                    {addresses.map((a) => (
                      <option key={a} value={a}>
                        {a}
                      </option>
                    ))}
                  </Select>
                )}
              </Field>
            ) : null}
          </div>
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
              options={(['1h', '24h', '7d', 'date'] as const).map((v) => ({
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
            <p className="text-caption text-text-3">{t('share.expiryHint')}</p>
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
            disabled={busy || items.length === 0 || !title.trim() || (lan && !chosen)}
            data-testid="share-submit"
          >
            {busy ? <Loader2 className="animate-spin" aria-hidden="true" /> : null}
            {busy ? t('share.creating') : tc(`share.submit.${channel}`)}
          </Button>
        </form>
      )}
    </SidePanel>
  );
}
