import { useTranslation } from 'react-i18next';
import { cn } from '@/lib/cn';

interface VarianceChipProps {
  favorable: boolean;
  /** Direction of the change (▲ increase, ▼ decrease), not its reading. */
  up: boolean;
  children: React.ReactNode;
  className?: string;
}

/**
 * Variance badge: arrow for the direction, colour for the reading
 * (favourable or not, never the sign — DESIGN §4).
 */
export function VarianceChip({ favorable, up, children, className }: VarianceChipProps) {
  const { t } = useTranslation();
  return (
    <span
      className={cn(
        'inline-flex h-6 items-center gap-1 rounded-sm px-1.5 text-caption font-semibold tabular',
        favorable ? 'bg-positive/10 text-positive-text' : 'bg-negative/10 text-negative',
        className,
      )}
    >
      <span aria-hidden="true">{up ? '▲' : '▼'}</span>
      <span className="sr-only">{favorable ? t('common.favorable') : t('common.unfavorable')}</span>
      {children}
    </span>
  );
}

/** Variance text coloured by its reading. */
export function VarianceText({ favorable, children }: { favorable: boolean; children: React.ReactNode }) {
  return (
    <span className={cn('tabular', favorable ? 'text-positive-text' : 'text-negative')}>{children}</span>
  );
}
