import type { ReactNode } from 'react';
import { cn } from '@/lib/cn';

interface ChartFrameProps {
  /** Message title: the sentence the visual demonstrates (DESIGN §6.1). */
  title: string;
  /** Measure, unit, period and scope (DESIGN §6.2). */
  subtitle: string;
  /** Source line (DESIGN §6.3). */
  source: string;
  /** Figure number shown before the title (« Fig. 2 »), DESIGN §6.11. */
  figure?: string | undefined;
  actions?: ReactNode;
  children: ReactNode;
  className?: string;
  titleId?: string;
}

/**
 * Editorial frame of every dashboard visual (registre « cabinet »): an ink
 * rule above, figure number, message title, subtitle, visual, source line.
 * No box and no shadow (DESIGN §5).
 */
export function ChartFrame({
  title,
  subtitle,
  source,
  figure,
  actions,
  children,
  className,
  titleId,
}: ChartFrameProps) {
  return (
    <section
      aria-labelledby={titleId}
      className={cn('flex min-w-0 flex-col border-t border-rule-strong', className)}
    >
      <header className="flex flex-col items-start justify-between gap-3 pt-4 sm:flex-row sm:gap-4">
        <div className="min-w-0">
          {figure ? <p className="kicker mb-1.5">{figure}</p> : null}
          <h2 id={titleId} className="text-h2 font-semibold tracking-tight text-balance text-text">
            {title}
          </h2>
          <p className="mt-1 text-small text-text-2">{subtitle}</p>
        </div>
        {actions}
      </header>
      <div className="flex-1 pt-4 pb-3">{children}</div>
      <footer className="border-t border-border py-2.5 text-caption text-text-3">{source}</footer>
    </section>
  );
}
