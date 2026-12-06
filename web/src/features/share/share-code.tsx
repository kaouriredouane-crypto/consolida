import { Check, Copy } from 'lucide-react';
import { useState } from 'react';
import { Button } from '@/components/ui/button';
import { useCodeT } from '@/lib/i18n-helpers';

/** Copy button that says « Copié » once the text is in the clipboard. */
export function CopyButton({ text, testId }: { text: string; testId: string }) {
  const { t } = useCodeT();
  const [copied, setCopied] = useState(false);
  const copy = async () => {
    try {
      await navigator.clipboard.writeText(text);
      setCopied(true);
    } catch {
      setCopied(false);
    }
  };
  return (
    <Button variant="secondary" size="sm" onClick={() => void copy()} data-testid={testId}>
      {copied ? <Check aria-hidden="true" /> : <Copy aria-hidden="true" />}
      {copied ? t('share.copied') : t('share.copy')}
    </Button>
  );
}

interface SecretProps {
  label: string;
  value: string;
  hint: string;
  testId: string;
  copyTestId: string;
}

/** A secret shown once (code of a file, PIN of a Wi-Fi share), with a copy button. */
export function ShareSecret({ label, value, hint, testId, copyTestId }: SecretProps) {
  return (
    <div className="flex flex-col gap-2 rounded-lg border border-accent/30 bg-accent-soft p-4">
      <p className="caption-label text-text-2">{label}</p>
      <div className="flex flex-wrap items-center justify-between gap-3">
        <output
          className="font-mono text-h2 font-semibold tracking-[0.12em] text-text tabular-nums select-all"
          data-testid={testId}
        >
          {value}
        </output>
        <CopyButton text={value} testId={copyTestId} />
      </div>
      <p className="text-caption text-text-2">{hint}</p>
    </div>
  );
}

/** Code of a share file, shown once. */
export function ShareCode({ code }: { code: string }) {
  const { t } = useCodeT();
  return (
    <ShareSecret
      label={t('share.code')}
      value={code}
      hint={t('share.codeHint')}
      testId="share-code"
      copyTestId="share-copy"
    />
  );
}
