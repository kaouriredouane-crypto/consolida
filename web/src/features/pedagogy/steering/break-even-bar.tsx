import { cn } from '@/lib/cn';

/**
 * Headcount against the break-even headcount: the bar fills up to the
 * headcount, the tick marks the break-even (scale: 1.5 × the larger one).
 */
export function BreakEvenBar({ headcount, breakEven }: { headcount: number; breakEven: number }) {
  const scale = Math.max(headcount, breakEven) * 1.25 || 1;
  const filled = Math.min(100, (headcount / scale) * 100);
  const tick = Math.min(100, (breakEven / scale) * 100);
  const covered = headcount >= breakEven;
  return (
    <span aria-hidden="true" className="relative hidden h-1.5 w-20 rounded-full bg-surface-2 sm:block">
      <span
        className={cn('absolute inset-y-0 start-0 rounded-full', covered ? 'bg-positive' : 'bg-negative')}
        style={{ width: `${filled}%` }}
      />
      <span className="absolute -inset-y-1 w-0.5 bg-text" style={{ insetInlineStart: `${tick}%` }} />
    </span>
  );
}
