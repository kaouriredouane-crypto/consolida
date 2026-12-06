import { ChevronLeft, ChevronRight, X } from 'lucide-react';
import { useCallback, useEffect, useState, type ReactNode } from 'react';
import { Button } from '@/components/ui/button';
import { useCodeT } from '@/lib/i18n-helpers';

export interface Slide {
  key: string;
  content: ReactNode;
}

interface Props {
  slides: Slide[];
  onClose: () => void;
}

/** True while a side panel or a dialog is open: it keeps its own keys. */
const dialogOpen = () => document.querySelector('[role="dialog"]') !== null;

/**
 * « Le mode comité » (DESIGN §5, signature): the summary as full-screen
 * pages, one figure per page, for a meeting. Arrows, Page Up / Down and
 * Space turn the pages, Escape leaves. The figures stay clickable (drill).
 */
export function Presenter({ slides, onClose }: Props) {
  const { t } = useCodeT();
  const [index, setIndex] = useState(0);
  const last = slides.length - 1;
  const go = useCallback((delta: number) => setIndex((i) => Math.min(last, Math.max(0, i + delta))), [last]);
  const close = useCallback(() => {
    if (document.fullscreenElement) void document.exitFullscreen().catch(() => undefined);
    onClose();
  }, [onClose]);

  useEffect(() => {
    // Full screen when the browser allows it; the page still works without.
    void document.documentElement.requestFullscreen?.().catch(() => undefined);
    const onKey = (e: KeyboardEvent) => {
      if (dialogOpen()) return;
      if (['ArrowRight', 'PageDown', ' '].includes(e.key)) {
        e.preventDefault();
        go(1);
      } else if (['ArrowLeft', 'PageUp'].includes(e.key)) {
        e.preventDefault();
        go(-1);
      } else if (e.key === 'Escape') {
        close();
      }
    };
    // Capture phase: an open drill panel must still be there to keep its Escape.
    window.addEventListener('keydown', onKey, true);
    return () => window.removeEventListener('keydown', onKey, true);
  }, [go, close]);

  const slide = slides[index];
  return (
    <div
      role="region"
      aria-label={t('summary.present.label')}
      aria-roledescription={t('summary.present.roledescription')}
      className="fixed inset-0 z-[35] flex flex-col bg-rule-strong p-3 md:p-6"
      data-testid="presenter"
    >
      <div className="relative flex min-h-0 flex-1 flex-col overflow-hidden bg-bg">
        <div
          key={slide?.key}
          className="presenter-page flex min-h-0 flex-1 flex-col overflow-y-auto px-6 py-8 md:px-16 md:py-12"
          aria-live="polite"
          data-testid="presenter-page"
        >
          <div className="mx-auto flex w-full max-w-[1200px] flex-1 flex-col justify-center gap-8">
            {slide?.content}
          </div>
        </div>
      </div>
      <div className="flex items-center gap-3 pt-3 text-small text-bg md:pt-4">
        <Button
          variant="ghost"
          size="icon"
          onClick={close}
          aria-label={t('summary.present.close')}
          className="text-bg hover:bg-bg/10 hover:text-bg"
          data-testid="presenter-close"
        >
          <X aria-hidden="true" />
        </Button>
        <span className="opacity-70">{t('summary.present.keys')}</span>
        <span className="ms-auto tabular" data-testid="presenter-counter">
          {index + 1} / {slides.length}
        </span>
        <Button
          variant="ghost"
          size="icon"
          onClick={() => go(-1)}
          disabled={index === 0}
          aria-label={t('summary.present.previous')}
          className="text-bg hover:bg-bg/10 hover:text-bg"
        >
          <ChevronLeft aria-hidden="true" />
        </Button>
        <Button
          variant="ghost"
          size="icon"
          onClick={() => go(1)}
          disabled={index === last}
          aria-label={t('summary.present.next')}
          className="text-bg hover:bg-bg/10 hover:text-bg"
          data-testid="presenter-next"
        >
          <ChevronRight aria-hidden="true" />
        </Button>
      </div>
    </div>
  );
}
