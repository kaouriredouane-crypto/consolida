import { useTranslation } from 'react-i18next';
import { cn } from '@/lib/cn';
import { formatAmount, formatCents, formatCompact, type Unit } from '@/lib/format';
import { Tooltip } from './tooltip';

interface AmountProps {
  cents: number;
  unit?: Unit | 'compact';
  className?: string;
}

/** Formatted amount with its exact value on hover (DESIGN §4). */
export function Amount({ cents, unit = 'compact', className }: AmountProps) {
  const { t } = useTranslation();
  const text = unit === 'compact' ? formatCompact(cents) : formatAmount(cents, unit);
  return (
    <Tooltip content={t('common.exactValue', { value: `${formatCents(cents)} MAD` })}>
      <span tabIndex={-1} className={cn('tabular', className)}>
        {text}
      </span>
    </Tooltip>
  );
}
