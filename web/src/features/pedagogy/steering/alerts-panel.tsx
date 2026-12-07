import { ArrowRight, CircleCheck } from 'lucide-react';
import { useState } from 'react';
import type { AlertSeverity } from '@/backend/generated/AlertSeverity';
import type { PedAlert } from '@/backend/generated/PedAlert';
import { Button } from '@/components/ui/button';
import { ChartFrame } from '@/components/ui/chart-frame';
import { StatusChip, type Tone } from '@/components/ui/status-chip';
import { formatInteger } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { alertDetail, alertTarget, groupByCode, type SteeringTarget } from './alert-text';

const SHOWN = 4;
const TONE: Record<AlertSeverity, Tone> = { CRITICAL: 'negative', WARNING: 'warning', INFO: 'neutral' };

interface AlertsPanelProps {
  alerts: PedAlert[];
  canEdit: boolean;
  source: string;
  onOpen: (target: Exclude<SteeringTarget, null>) => void;
}

/** Alerts centre (v1.1): every threshold of the engines, critical first. */
export function AlertsPanel({ alerts, canEdit, source, onOpen }: AlertsPanelProps) {
  const { t, tc } = useCodeT();
  const [open, setOpen] = useState<string[]>([]);
  const critical = alerts.filter((a) => a.severity === 'CRITICAL').length;
  return (
    <ChartFrame
      figure={t('pedagogy.steering.alerts.kicker')}
      title={
        alerts.length === 0
          ? t('pedagogy.steering.alerts.titleNone')
          : t('pedagogy.steering.alerts.title', {
              count: formatInteger(alerts.length),
              critical: formatInteger(critical),
            })
      }
      subtitle={t('pedagogy.steering.alerts.subtitle')}
      source={source}
    >
      {alerts.length === 0 ? (
        <p className="flex items-center gap-2 text-small text-positive-text" data-testid="steering-no-alert">
          <CircleCheck className="size-4" aria-hidden="true" />
          {t('pedagogy.steering.alerts.none')}
        </p>
      ) : (
        <ul className="flex flex-col divide-y divide-border" data-testid="steering-alerts">
          {groupByCode(alerts).map(([code, items]) => {
            const first = items[0];
            if (!first) return null;
            const target = alertTarget(code, canEdit);
            const expanded = open.includes(code);
            const visible = expanded ? items : items.slice(0, SHOWN);
            return (
              <li key={code} className="flex flex-col gap-2 py-3 first:pt-0" data-testid={`alert-${code}`}>
                <div className="flex flex-wrap items-center gap-x-3 gap-y-1.5">
                  <StatusChip tone={TONE[first.severity]}>
                    {tc(`pedagogy.steering.alerts.severity.${first.severity}`)}
                  </StatusChip>
                  <h3 className="min-w-0 flex-1 text-small font-semibold text-text">
                    {tc(`pedagogy.steering.alerts.codes.${code}`)}
                    {items.length > 1 ? (
                      <span className="ms-2 font-normal text-text-3 tabular">
                        {formatInteger(items.length)}
                      </span>
                    ) : null}
                  </h3>
                  {target ? (
                    <Button variant="ghost" size="sm" onClick={() => onOpen(target)}>
                      {tc(`pedagogy.steering.alerts.open.${target}`)}
                      <ArrowRight className="size-3.5 rtl:rotate-180" aria-hidden="true" />
                    </Button>
                  ) : null}
                </div>
                <ul className="flex flex-col gap-1 ps-1">
                  {visible.map((a, i) => (
                    <li
                      key={`${a.subject}-${a.line ?? ''}-${i}`}
                      className="flex flex-wrap items-baseline gap-x-2 text-small"
                    >
                      {a.subject ? <span className="font-medium text-text-2">{a.subject}</span> : null}
                      <span className="text-text-3 tabular">{alertDetail(a, tc)}</span>
                    </li>
                  ))}
                </ul>
                {items.length > SHOWN ? (
                  <Button
                    variant="ghost"
                    size="sm"
                    className="self-start"
                    aria-expanded={expanded}
                    onClick={() => setOpen((o) => (expanded ? o.filter((c) => c !== code) : [...o, code]))}
                  >
                    {expanded
                      ? t('pedagogy.steering.alerts.less')
                      : t('pedagogy.steering.alerts.more', {
                          count: formatInteger(items.length - SHOWN),
                        })}
                  </Button>
                ) : null}
              </li>
            );
          })}
        </ul>
      )}
    </ChartFrame>
  );
}
