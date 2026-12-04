import { CircleAlert, CircleCheck, CircleMinus, TriangleAlert } from 'lucide-react';
import type { ControlCheck } from '@/backend/generated/ControlCheck';
import type { ControlStatus } from '@/backend/generated/ControlStatus';
import { StatusChip, type Tone } from '@/components/ui/status-chip';
import { cn } from '@/lib/cn';
import { formatInteger } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';

export const statusTone: Record<ControlStatus, Tone> = {
  OK: 'positive',
  WARNING: 'warning',
  ALERT: 'negative',
  UNAVAILABLE: 'neutral',
};

const icons = {
  OK: CircleCheck,
  WARNING: TriangleAlert,
  ALERT: CircleAlert,
  UNAVAILABLE: CircleMinus,
} as const;

const iconColor: Record<ControlStatus, string> = {
  OK: 'text-positive',
  WARNING: 'text-warning',
  ALERT: 'text-negative',
  UNAVAILABLE: 'text-text-3',
};

/** One card per control, linking to its detail below. */
export function CheckGrid({ checks }: { checks: ControlCheck[] }) {
  const { tc } = useCodeT();
  return (
    <ul className="grid gap-3 sm:grid-cols-2 lg:grid-cols-4" data-testid="control-checks">
      {checks.map((c) => {
        const Icon = icons[c.status];
        return (
          <li key={c.code}>
            <a
              href={`#control-${c.code}`}
              onClick={(e) => {
                // Hash routing: scroll to the section without changing the route.
                e.preventDefault();
                document
                  .getElementById(`control-${c.code}`)
                  ?.scrollIntoView({ behavior: 'smooth', block: 'start' });
              }}
              className={cn(
                'flex h-full flex-col gap-2 rounded-md border bg-surface px-4 py-3 shadow-card hover:border-accent focus-visible:outline-2 focus-visible:outline-accent',
                c.status === 'ALERT' ? 'border-negative/40' : 'border-border',
              )}
              data-testid="control-check"
              data-code={c.code}
              data-status={c.status}
            >
              <span className="flex items-center justify-between gap-2">
                <span className="flex items-center gap-2 text-small font-semibold text-text">
                  <Icon className={cn('size-4 shrink-0', iconColor[c.status])} aria-hidden="true" />
                  {tc(`controls.checks.${c.code}.title`)}
                </span>
                <StatusChip tone={statusTone[c.status]}>{tc(`controls.status.${c.status}`)}</StatusChip>
              </span>
              <span className="text-caption text-text-2">
                {tc(`controls.checks.${c.code}.count`, { count: formatInteger(c.count) })}
              </span>
            </a>
          </li>
        );
      })}
    </ul>
  );
}
