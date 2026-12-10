import { Check, RotateCcw, X } from 'lucide-react';
import type { IfrsItem } from '@/backend/generated/IfrsItem';
import { Button } from '@/components/ui/button';
import { Card, CardBody, CardFooter, CardHeader } from '@/components/ui/card';
import { StatusChip } from '@/components/ui/status-chip';
import { money } from '@/features/assets/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { useFilters } from '@/stores/filters';
import { citation, statusTone } from './format';
import { ProposalLines } from './proposal-lines';

function Effect(props: { label: string; value: number; unit: Parameters<typeof money>[1] }) {
  return (
    <div className="flex min-w-0 flex-col">
      <span className="caption-label text-text-3">{props.label}</span>
      <span className="tabular font-semibold">{money(props.value, props.unit)}</span>
    </div>
  );
}

/** One proposed restatement: standard and paragraphs, basis, lines, effects and decision. */
export function ProposalCard(props: {
  item: IfrsItem;
  entityName: string;
  canDecide: boolean;
  pending: boolean;
  onValidate: () => void;
  onReject: () => void;
  onReset: () => void;
}) {
  const { t, tc } = useCodeT();
  const unit = useFilters((s) => s.unit);
  const { proposal: p, status } = props.item;
  const id = `${p.entity}-${p.standard}`;
  return (
    <Card data-testid={`ifrs-card-${id}`}>
      <CardHeader
        title={`${tc(`ifrs.standards.${p.standard}.title`)} · ${p.entity}`}
        subtitle={`${props.entityName} — ${tc(`ifrs.standards.${p.standard}.summary`)}`}
        action={
          <div className="flex flex-wrap items-center justify-end gap-2">
            <StatusChip tone="accent">{citation(p.standard, p.paragraphs)}</StatusChip>
            <StatusChip tone={p.basis === 'ESTIMATE' ? 'warning' : 'neutral'}>
              {tc(`ifrs.basis.${p.basis}`)}
            </StatusChip>
            <span data-testid={`ifrs-status-${id}`}>
              <StatusChip tone={statusTone(status)}>{tc(`ifrs.status.${status}`)}</StatusChip>
            </span>
          </div>
        }
      />
      <CardBody>
        <div className="flex flex-col gap-4">
          <ProposalLines proposal={p} id={id} />
          <div className="grid grid-cols-1 gap-3 border-t border-border pt-3 sm:grid-cols-3 sm:gap-4">
            <Effect label={t('ifrs.effects.equity')} value={p.equityOpening} unit={unit} />
            <Effect label={t('ifrs.effects.result')} value={p.result} unit={unit} />
            <Effect label={t('ifrs.effects.oci')} value={p.oci} unit={unit} />
          </div>
          {props.item.changed ? (
            <p className="text-small text-warning-text" data-testid={`ifrs-changed-${id}`}>
              {t('ifrs.decision.changed')}
            </p>
          ) : null}
        </div>
      </CardBody>
      <CardFooter>
        <div className="flex w-full flex-wrap items-center justify-between gap-3">
          <p className="text-caption text-text-3">
            {props.item.decidedBy
              ? t('ifrs.decision.by', {
                  user: props.item.decidedBy,
                  date: (props.item.decidedAt ?? '').slice(0, 10),
                })
              : t('ifrs.decision.none')}
            {props.item.reason ? ` — ${t('ifrs.decision.reason', { reason: props.item.reason })}` : ''}
          </p>
          {props.canDecide ? (
            <div className="flex gap-2">
              {status === 'PROPOSED' ? (
                <>
                  <Button
                    variant="secondary"
                    disabled={props.pending}
                    onClick={props.onReject}
                    data-testid={`ifrs-reject-${id}`}
                  >
                    <X className="size-4" aria-hidden="true" />
                    {t('ifrs.decision.reject')}
                  </Button>
                  <Button
                    disabled={props.pending}
                    onClick={props.onValidate}
                    data-testid={`ifrs-validate-${id}`}
                  >
                    <Check className="size-4" aria-hidden="true" />
                    {t('ifrs.decision.validate')}
                  </Button>
                </>
              ) : (
                <Button
                  variant="ghost"
                  disabled={props.pending}
                  onClick={props.onReset}
                  data-testid={`ifrs-reset-${id}`}
                >
                  <RotateCcw className="size-4" aria-hidden="true" />
                  {t('ifrs.decision.reset')}
                </Button>
              )}
            </div>
          ) : null}
        </div>
      </CardFooter>
    </Card>
  );
}
