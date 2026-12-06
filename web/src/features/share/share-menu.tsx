import { Check, Plus, Share2 } from 'lucide-react';
import { useState } from 'react';
import type { ExportContext } from '@/backend/generated/ExportContext';
import { Button } from '@/components/ui/button';
import { Popover } from '@/components/ui/popover';
import { useToasts } from '@/components/ui/toast';
import { useCodeT } from '@/lib/i18n-helpers';
import { useCan } from '@/project/use-project';
import { useExportStore } from '@/features/export/export-store';
import { useShareBasket } from './basket-store';
import { SharePanel } from './share-panel';

/** Context used only to read the title of a page when it is added. */
const LABEL_CTX: ExportContext = {
  holdingName: '',
  currency: 'MAD',
  accent: null,
  logo: null,
  author: '',
  generatedAt: '',
  maskNames: true,
  aliases: {},
};

/**
 * « Partager » button of the page header (PRD §12): adds the page on
 * screen, with its filters, to the next share, then creates the share.
 * Hidden for the roles that may not share (PRD §13.1).
 */
export function ShareMenu() {
  const { t, tc } = useCodeT();
  const entry = useExportStore((s) => s.entry);
  const allowed = useCan('SHARE_EXPORT');
  const items = useShareBasket((s) => s.items);
  const add = useShareBasket((s) => s.add);
  const push = useToasts((s) => s.push);
  const [open, setOpen] = useState(false);
  const [panel, setPanel] = useState(false);
  if (!allowed || (!entry && items.length === 0)) return null;

  const key = entry ? `${entry.page}${window.location.hash}${window.location.search}` : '';
  const present = items.some((i) => i.key === key);

  const addPage = () => {
    if (!entry) return;
    const page = entry.build(LABEL_CTX);
    const result = add({
      key,
      page: entry.page,
      label: page.title,
      detail: page.sheets[0]?.subtitle ?? '',
      build: entry.build,
    });
    push({ text: tc(`share.basket.${result}`, { title: page.title }) });
  };

  return (
    <>
      <Popover
        label={t('share.button')}
        className="w-80"
        open={open}
        onOpenChange={setOpen}
        trigger={
          <Button variant="secondary" data-testid="share-menu">
            <Share2 aria-hidden="true" />
            {t('share.button')}
            {items.length ? (
              <span
                className="rounded-sm bg-accent-soft px-1.5 text-caption text-accent"
                data-testid="share-count"
              >
                {items.length}
              </span>
            ) : null}
          </Button>
        }
      >
        <div className="flex flex-col gap-3">
          <p className="text-small font-semibold text-text">{t('share.title')}</p>
          <p className="text-caption text-text-2">{t('share.menuHint')}</p>
          {entry ? (
            <Button
              variant="ghost"
              className="justify-start"
              disabled={present}
              onClick={addPage}
              data-testid="share-add"
            >
              {present ? <Check aria-hidden="true" /> : <Plus aria-hidden="true" />}
              {present ? t('share.added') : t('share.add')}
            </Button>
          ) : null}
          <Button
            disabled={items.length === 0}
            onClick={() => {
              setOpen(false);
              setPanel(true);
            }}
            data-testid="share-create"
          >
            {t('share.create', { count: String(items.length) })}
          </Button>
        </div>
      </Popover>
      {panel ? <SharePanel onClose={() => setPanel(false)} /> : null}
    </>
  );
}
