import { Lock } from 'lucide-react';
import type { ReactNode } from 'react';
import { cn } from '@/lib/cn';

export type Tone = 'neutral' | 'accent' | 'positive' | 'warning' | 'negative' | 'locked';

const tones: Record<Tone, string> = {
  neutral: 'text-text-2 bg-surface-2',
  accent: 'text-accent bg-accent-soft',
  positive: 'text-positive-text bg-positive/10',
  warning: 'text-warning-text bg-warning/12',
  negative: 'text-negative-text bg-negative/10',
  locked: 'text-surface bg-graphite',
};

/** Status chips (DESIGN §5): draft, submitted, validated, locked… */
export function StatusChip({
  tone = 'neutral',
  children,
  className,
}: {
  tone?: Tone;
  children: ReactNode;
  className?: string;
}) {
  return (
    <span
      className={cn(
        'inline-flex h-6 shrink-0 items-center gap-1.5 rounded-sm px-2 text-caption font-medium whitespace-nowrap',
        tones[tone],
        className,
      )}
    >
      {tone === 'locked' ? (
        <Lock className="size-3" aria-hidden="true" />
      ) : (
        <span aria-hidden="true" className="size-1.5 rounded-full bg-current" />
      )}
      {children}
    </span>
  );
}
