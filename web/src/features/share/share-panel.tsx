import { useQueryClient } from '@tanstack/react-query';
import { Link } from '@tanstack/react-router';
import { Loader2, X } from 'lucide-react';
import { useState } from 'react';
import viewerTemplate from 'virtual:share-viewer';
import { getBackend } from '@/backend';
import type { ExportContext } from '@/backend/generated/ExportContext';
import type { ShareFileResult } from '@/backend/generated/ShareFileResult';
import { Button } from '@/components/ui/button';
import { Field, Input } from '@/components/ui/field';
import { SegmentedControl } from '@/components/ui/segmented-control';
import { SidePanel } from '@/components/ui/side-panel';
import { errorMessage } from '@/lib/errors';
import { useCodeT } from '@/lib/i18n-helpers';
import { rpc } from '@/project/use-project';
import { useShareBasket } from './basket-store';
import { ShareCode } from './share-code';
import { expiryMs, shareFileName, shareHtml, type ExpiryChoice } from './share-file';
import { toSnapshot } from './snapshot';

/**
 * Creation of a share file (PRD §12, channel 3): title, views, expiry and
 * masking of names; the file is saved and its code shown once.
 */
export function SharePanel({ onClose }: { onClose: () => void }) {
  const { t, tc, i18n } = useCodeT();
  const lang = i18n.language === 'en' ? 'en' : 'fr';
  const items = useShareBasket((s) => s.items);
  const remove = useShareBasket((s) => s.remove);
  const clear = useShareBasket((s) => s.clear);
  const queryClient = useQueryClient();
  const [title, setTitle] = useState(() => items[0]?.label ?? '');
  const [choice, setChoice] = useState<ExpiryChoice>('24h');
  const [date, setDate] = useState('');
  const [mask, setMask] = useState(true);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [done, setDone] = useState<{ result: ShareFileResult; file: string } | null>(null);

  const create = async () => {
    const expires = expiryMs(choice, Date.now(), date);
    if (expires === null) return setError(t('share.errors.expiry'));
    setBusy(true);
    setError(null);
    try {
      const pages = items.map((i) => i.page);
      const ctx = await rpc<ExportContext>({ cmd: 'shareStart', args: { pages, maskNames: mask } });
      const tr = (k: string, v?: Record<string, string>) => tc(k, v);
      const snapshot = toSnapshot(
        items.map((i) => i.build(ctx)),
        ctx,
        { title: title.trim(), lang, expiresMs: expires },
        tr,
      );
      const result = await rpc<ShareFileResult>({
        cmd: 'shareFileCreate',
        args: {
          title,
          pages,
          views: items.length,
          maskNames: mask,
          expiresMs: expires,
          snapshot: JSON.stringify(snapshot),
        },
      });
      const file = shareFileName(result.share.title, ctx.generatedAt);
      const bytes = new TextEncoder().encode(shareHtml(viewerTemplate, result.envelope, lang));
      await (await getBackend()).saveFile(file, bytes);
      void queryClient.invalidateQueries({ queryKey: ['shares'] });
      clear();
      setDone({ result, file });
    } catch (e) {
      setError(e instanceof Error && e.message.startsWith('share.') ? tc(e.message) : errorMessage(t, e));
    } finally {
      setBusy(false);
    }
  };

  return (
    <SidePanel
      open
      onOpenChange={(o) => (o ? undefined : onClose())}
      title={done ? t('share.doneTitle') : t('share.panelTitle')}
      description={done ? t('share.doneBody') : t('share.panelBody')}
    >
      {done ? (
        <div className="flex flex-col gap-4" data-testid="share-done">
          <ShareCode code={done.result.code} />
          <p className="text-small text-text-2">{t('share.saved', { file: done.file })}</p>
          <p className="text-small text-text-2">
            {t('share.expires', {
              date: new Date(done.result.share.expiresMs).toLocaleString(i18n.language),
            })}
          </p>
          <div className="flex flex-wrap gap-2">
            <Button asChild variant="secondary">
              <Link to="/shares" onClick={onClose}>
                {t('share.openList')}
              </Link>
            </Button>
            <Button onClick={onClose}>{t('common.close')}</Button>
          </div>
        </div>
      ) : (
        <form
          className="flex flex-col gap-5"
          data-testid="share-panel"
          onSubmit={(e) => {
            e.preventDefault();
            void create();
          }}
        >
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
          <p className="rounded-md bg-surface-2 px-3 py-2 text-caption text-text-2">{t('share.notice')}</p>
          {error ? (
            <p role="alert" className="text-small text-negative" data-testid="share-error">
              {error}
            </p>
          ) : null}
          <Button
            type="submit"
            disabled={busy || items.length === 0 || !title.trim()}
            data-testid="share-submit"
          >
            {busy ? <Loader2 className="animate-spin" aria-hidden="true" /> : null}
            {busy ? t('share.creating') : t('share.submit')}
          </Button>
        </form>
      )}
    </SidePanel>
  );
}
