import { Check, Copy } from 'lucide-react';
import { useState } from 'react';
import { Button } from '@/components/ui/button';
import { useCodeT } from '@/lib/i18n-helpers';

/** Code of a share file, shown once, with a copy button. */
export function ShareCode({ code }: { code: string }) {
  const { t } = useCodeT();
  const [copied, setCopied] = useState(false);
  const copy = async () => {
    try {
      await navigator.clipboard.writeText(code);
      setCopied(true);
    } catch {
      setCopied(false);
    }
  };
  return (
    <div className="flex flex-col gap-2 rounded-lg border border-accent/30 bg-accent-soft p-4">
      <p className="caption-label text-text-2">{t('share.code')}</p>
      <div className="flex flex-wrap items-center justify-between gap-3">
        <output
          className="font-mono text-h2 font-semibold tracking-[0.12em] text-text tabular-nums select-all"
          data-testid="share-code"
        >
          {code}
        </output>
        <Button variant="secondary" size="sm" onClick={() => void copy()} data-testid="share-copy">
          {copied ? <Check aria-hidden="true" /> : <Copy aria-hidden="true" />}
          {copied ? t('share.copied') : t('share.copy')}
        </Button>
      </div>
      <p className="text-caption text-text-2">{t('share.codeHint')}</p>
    </div>
  );
}
