import { useQueryClient } from '@tanstack/react-query';
import { useState } from 'react';
import viewerTemplate from 'virtual:share-viewer';
import { getBackend } from '@/backend';
import type { ExportContext } from '@/backend/generated/ExportContext';
import type { ShareFileRequest } from '@/backend/generated/ShareFileRequest';
import type { ShareFileResult } from '@/backend/generated/ShareFileResult';
import type { ShareLanLink } from '@/backend/generated/ShareLanLink';
import { errorMessage } from '@/lib/errors';
import { useCodeT } from '@/lib/i18n-helpers';
import { rpc } from '@/project/use-project';
import { useShareBasket } from './basket-store';
import { expiryMs, shareFileName, shareHtml, type ExpiryChoice } from './share-file';
import { toSnapshot } from './snapshot';

export type ShareChoice = 'FILE' | 'LAN' | 'TUNNEL';

export type ShareDone =
  | { channel: 'FILE'; result: ShareFileResult; file: string }
  | { channel: 'LAN' | 'TUNNEL'; link: ShareLanLink };

export interface ShareOptions {
  channel: ShareChoice;
  title: string;
  choice: ExpiryChoice;
  date: string;
  mask: boolean;
  /** Address of this computer on the local network (Wi-Fi share). */
  address: string;
}

/**
 * Creation of a share: the snapshot is built from the views of the basket,
 * then sealed by the core and either saved as a file (channel 3) or served
 * on the local network (channel 1) or through the Internet tunnel
 * (channel 2) by the desktop application.
 */
export function useShareCreate() {
  const { t, tc, i18n } = useCodeT();
  const lang = i18n.language === 'en' ? 'en' : 'fr';
  const items = useShareBasket((s) => s.items);
  const clear = useShareBasket((s) => s.clear);
  const queryClient = useQueryClient();
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [done, setDone] = useState<ShareDone | null>(null);

  const create = async (o: ShareOptions) => {
    const expires = expiryMs(o.choice, Date.now(), o.date);
    if (expires === null) return setError(t('share.errors.expiry'));
    setBusy(true);
    setError(null);
    try {
      const pages = items.map((i) => i.page);
      const ctx = await rpc<ExportContext>({ cmd: 'shareStart', args: { pages, maskNames: o.mask } });
      const tr = (k: string, v?: Record<string, string>) => tc(k, v);
      const snapshot = toSnapshot(
        items.map((i) => i.build(ctx)),
        ctx,
        { title: o.title.trim(), lang, expiresMs: expires },
        tr,
      );
      const share: ShareFileRequest = {
        title: o.title,
        pages,
        views: items.length,
        maskNames: o.mask,
        expiresMs: expires,
        snapshot: JSON.stringify(snapshot),
      };
      const backend = await getBackend();
      if (o.channel === 'LAN') {
        const link = await backend.shareLanCreate({ share, address: o.address });
        setDone({ channel: 'LAN', link });
      } else if (o.channel === 'TUNNEL') {
        const link = await backend.shareTunnelCreate(share);
        setDone({ channel: 'TUNNEL', link });
      } else {
        const result = await rpc<ShareFileResult>({ cmd: 'shareFileCreate', args: share });
        const file = shareFileName(result.share.title, ctx.generatedAt);
        const bytes = new TextEncoder().encode(shareHtml(viewerTemplate, result.envelope, lang));
        await backend.saveFile(file, bytes);
        setDone({ channel: 'FILE', result, file });
      }
      void queryClient.invalidateQueries({ queryKey: ['shares'] });
      clear();
    } catch (e) {
      setError(e instanceof Error && e.message.startsWith('share.') ? tc(e.message) : errorMessage(t, e));
    } finally {
      setBusy(false);
    }
  };

  return { items, busy, error, done, create };
}
