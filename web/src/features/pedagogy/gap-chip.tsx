import { VarianceChip } from '@/components/ui/variance';
import { formatSignedCompact } from '@/lib/format';

/**
 * Cost difference computed by the core: an increase of cost is unfavourable.
 * A zero difference is shown as a dash.
 */
export function CostGap({ value, testId }: { value: number | null; testId?: string }) {
  if (value === null || value === 0) {
    return (
      <span className="text-text-3" data-testid={testId}>
        —
      </span>
    );
  }
  return (
    <span data-testid={testId}>
      <VarianceChip favorable={value < 0} up={value > 0}>
        {formatSignedCompact(value)}
      </VarianceChip>
    </span>
  );
}
