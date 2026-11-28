import type { ReactNode } from 'react';
import { cn } from '@/lib/cn';

type Tone = 'positive' | 'neutral' | 'accent';

const tones: Record<Tone, string> = {
  positive: 'text-positive bg-positive/10',
  neutral: 'text-text-2 bg-surface-2',
  accent: 'text-accent bg-accent-soft',
};

export function StatusChip({ tone = 'neutral', children }: { tone?: Tone; children: ReactNode }) {
  return (
    <span
      className={cn(
        'inline-flex h-6 items-center gap-1.5 rounded-sm px-2 text-caption font-medium',
        tones[tone],
      )}
    >
      <span aria-hidden="true" className="size-1.5 rounded-full bg-current" />
      {children}
    </span>
  );
}
