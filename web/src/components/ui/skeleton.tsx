import type { HTMLAttributes } from 'react';
import { cn } from '@/lib/cn';

/** Loading placeholder that mirrors the final layout (DESIGN §5). */
export function Skeleton({ className, ...props }: HTMLAttributes<HTMLDivElement>) {
  return (
    <div
      aria-hidden="true"
      className={cn('animate-pulse rounded-sm bg-surface-2 motion-reduce:animate-none', className)}
      {...props}
    />
  );
}
