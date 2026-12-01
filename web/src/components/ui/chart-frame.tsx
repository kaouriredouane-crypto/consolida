import type { ReactNode } from 'react';
import { cn } from '@/lib/cn';

interface ChartFrameProps {
  /** Message title: the sentence the visual demonstrates (DESIGN §6.1). */
  title: string;
  /** Measure, unit, period and scope (DESIGN §6.2). */
  subtitle: string;
  /** Source line (DESIGN §6.3). */
  source: string;
  actions?: ReactNode;
  children: ReactNode;
  className?: string;
  titleId?: string;
}

/** Editorial frame of every dashboard visual (registre « cabinet »). */
export function ChartFrame({
  title,
  subtitle,
  source,
  actions,
  children,
  className,
  titleId,
}: ChartFrameProps) {
  return (
    <section
      aria-labelledby={titleId}
      className={cn(
        'flex min-w-0 flex-col rounded-md border border-border bg-surface shadow-card',
        className,
      )}
    >
      <header className="flex flex-col items-start justify-between gap-3 px-5 pt-5 sm:flex-row sm:gap-4 sm:px-6">
        <div className="min-w-0">
          <h2 id={titleId} className="text-h3 font-semibold text-balance text-text">
            {title}
          </h2>
          <p className="mt-1 text-small text-text-2">{subtitle}</p>
        </div>
        {actions}
      </header>
      <div className="flex-1 px-5 pt-4 pb-3 sm:px-6">{children}</div>
      <footer className="border-t border-border px-5 py-2.5 text-caption text-text-3 sm:px-6">
        {source}
      </footer>
    </section>
  );
}
