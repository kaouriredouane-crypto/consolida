import { useState } from 'react';
import type { PlanFlow } from '@/backend/generated/PlanFlow';
import { Button } from '@/components/ui/button';
import { ChartFrame } from '@/components/ui/chart-frame';
import { Input } from '@/components/ui/field';
import { useToasts } from '@/components/ui/toast';
import { errorMessage } from '@/lib/errors';
import { useCodeT } from '@/lib/i18n-helpers';
import { parseScaled, scaledToText } from '@/lib/parse-input';
import { CATEGORIES, SIGNED } from './format';
import { useTreasuryPlanSaveFlows } from './use-treasury-plan';

const id = (category: string, period: string) => `${category}|${period}`;

/** Flows entered by hand for one entity: one amount per category and month. */
export function FlowsCard(props: {
  entity: string;
  name: string;
  months: string[];
  flows: PlanFlow[];
  currency: string;
  canEdit: boolean;
}) {
  const { t, tc } = useCodeT();
  const push = useToasts((s) => s.push);
  const save = useTreasuryPlanSaveFlows();
  const stored = new Map(props.flows.map((f) => [id(f.category, f.period), f.cents]));
  const [texts, setTexts] = useState<Record<string, string>>({});
  const text = (k: string) => texts[k] ?? (stored.has(k) ? scaledToText(stored.get(k) ?? 0) : '');
  const parse = (k: string, category: string) => {
    const s = text(k).trim();
    return s === '' ? 0 : parseScaled(s, 2, SIGNED.has(category));
  };
  const changed: PlanFlow[] = [];
  let invalid = false;
  for (const category of CATEGORIES)
    for (const period of props.months) {
      const k = id(category, period);
      if (texts[k] === undefined) continue;
      const cents = parse(k, category);
      if (cents === null) invalid = true;
      else if (cents !== (stored.get(k) ?? 0)) changed.push({ category, period, cents });
    }
  const commit = () => {
    if (invalid || changed.length === 0) return;
    save.mutate(
      { entity: props.entity, flows: changed },
      {
        onSuccess: () => {
          setTexts({});
          push({ text: t('treasuryPlan.flows.saved', { entity: props.name }) });
        },
        onError: (e) => push({ text: errorMessage(t, e) }),
      },
    );
  };
  return (
    <ChartFrame
      title={t('treasuryPlan.flows.title', { entity: props.name })}
      subtitle={t('treasuryPlan.flows.subtitle', { currency: props.currency })}
      source={t('treasuryPlan.flows.source')}
      figure={t('treasury.figure', { n: 4 })}
      titleId="tp-flows-title"
    >
      <div tabIndex={0} className="scroll-region overflow-x-auto rounded-md border border-border bg-surface">
        <table className="w-full text-small" data-testid="tp-flows">
          <caption className="sr-only">{t('treasuryPlan.flows.title', { entity: props.name })}</caption>
          <thead className="text-caption text-text-3">
            <tr>
              <th scope="col" className="sticky start-0 bg-surface px-3 py-2 text-start font-medium">
                {t('treasuryPlan.flows.category')}
              </th>
              {props.months.map((m) => (
                <th key={m} scope="col" className="px-3 py-2 text-end font-medium">
                  {m}
                </th>
              ))}
            </tr>
          </thead>
          <tbody>
            {CATEGORIES.map((category) => (
              <tr key={category} className="border-t border-border" data-testid={`tp-flow-${category}`}>
                <th
                  scope="row"
                  className="sticky start-0 min-w-40 bg-surface md:min-w-56 px-3 py-2 text-start font-medium"
                >
                  {tc(`treasuryPlan.lines.${category}`)}
                  {SIGNED.has(category) ? (
                    <span className="block text-caption font-normal text-text-3">
                      {t('treasuryPlan.flows.signed')}
                    </span>
                  ) : null}
                </th>
                {props.months.map((period) => {
                  const k = id(category, period);
                  return (
                    <td key={period} className="px-2 py-1.5 text-end">
                      <Input
                        value={text(k)}
                        inputMode="decimal"
                        invalid={parse(k, category) === null}
                        disabled={!props.canEdit || save.isPending}
                        aria-label={t('treasuryPlan.flows.cell', {
                          category: tc(`treasuryPlan.lines.${category}`),
                          period,
                        })}
                        className="h-8 w-28 text-end tabular"
                        data-testid={`tp-flow-${category}-${period}`}
                        onChange={(e) => setTexts((s) => ({ ...s, [k]: e.target.value }))}
                        onKeyDown={(e) => {
                          if (e.key === 'Enter') commit();
                        }}
                      />
                    </td>
                  );
                })}
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      {props.canEdit ? (
        <div className="mt-4 flex flex-wrap items-center justify-end gap-3">
          {invalid ? (
            <span className="text-small text-negative-text">{t('treasuryPlan.errors.flow')}</span>
          ) : null}
          <Button variant="ghost" disabled={changed.length === 0 && !invalid} onClick={() => setTexts({})}>
            {t('treasuryPlan.flows.reset')}
          </Button>
          <Button
            disabled={invalid || changed.length === 0 || save.isPending}
            data-testid="tp-flows-save"
            onClick={commit}
          >
            {t('treasuryPlan.flows.save', { count: String(changed.length) })}
          </Button>
        </div>
      ) : null}
    </ChartFrame>
  );
}
