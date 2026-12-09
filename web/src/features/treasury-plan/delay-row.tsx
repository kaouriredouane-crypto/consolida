import { useState } from 'react';
import type { DelayMode } from '@/backend/generated/DelayMode';
import type { PlanEntity } from '@/backend/generated/PlanEntity';
import { Button } from '@/components/ui/button';
import { Input, Select } from '@/components/ui/field';
import { useToasts } from '@/components/ui/toast';
import { formatBps } from '@/lib/format';
import { errorMessage } from '@/lib/errors';
import { useCodeT } from '@/lib/i18n-helpers';
import { parseScaled, scaledToText } from '@/lib/parse-input';
import { formatDays } from '@/features/treasury/format';
import { useTreasuryPlanSetDelays } from './use-treasury-plan';

const CELL = 'px-3 py-2 text-end tabular whitespace-nowrap';
const MAX = 36_500;

/** Delays of one entity: its actual DSO and DPO, or delays entered. */
export function DelayRow({ e }: { e: PlanEntity }) {
  const { t, tc } = useCodeT();
  const push = useToasts((s) => s.push);
  const save = useTreasuryPlanSetDelays();
  const [mode, setMode] = useState<DelayMode>(e.setting.mode);
  const [dso, setDso] = useState(scaledToText(e.setting.mode === 'MANUAL' ? e.setting.dso : e.dso, 1));
  const [dpo, setDpo] = useState(scaledToText(e.setting.mode === 'MANUAL' ? e.setting.dpo : e.dpo, 1));
  const dsoV = parseScaled(dso, 1);
  const dpoV = parseScaled(dpo, 1);
  const bad = (v: number | null) => v === null || v > MAX;
  const manual = mode === 'MANUAL';
  const dirty = mode !== e.setting.mode || (manual && (dsoV !== e.setting.dso || dpoV !== e.setting.dpo));
  const invalid = manual && (bad(dsoV) || bad(dpoV));
  const commit = () => {
    if (!dirty || invalid) return;
    save.mutate(
      { entity: e.entity, setting: { mode, dso: manual ? (dsoV ?? 0) : 0, dpo: manual ? (dpoV ?? 0) : 0 } },
      {
        onSuccess: () => push({ text: t('treasuryPlan.delays.saved', { entity: e.name }) }),
        onError: (err) => push({ text: errorMessage(t, err) }),
      },
    );
  };
  const field = (value: string, set: (s: string) => void, v: number | null, key: 'dso' | 'dpo') => (
    <span className="inline-flex items-center justify-end gap-1">
      <Input
        value={value}
        inputMode="decimal"
        invalid={manual && bad(v)}
        disabled={!manual || save.isPending}
        aria-label={t(`treasuryPlan.delays.${key}Label`, { entity: e.name })}
        className="h-8 w-20 text-end tabular"
        data-testid={`tp-${key}-${e.entity}`}
        onChange={(ev) => set(ev.target.value)}
        onKeyDown={(ev) => {
          if (ev.key === 'Enter') commit();
        }}
      />
      <span className="text-text-3">{tc('treasuryPlan.delays.unit')}</span>
    </span>
  );
  return (
    <tr className="border-t border-border hover:bg-surface-2" data-testid={`tp-delay-${e.entity}`}>
      <th scope="row" className="min-w-48 px-3 py-2 text-start font-medium">
        {e.name}
        <span className="ms-2 text-caption text-text-3">{e.entity}</span>
      </th>
      <td className={CELL}>{formatBps(e.vatBps)}</td>
      <td className={CELL}>{formatDays(tc, e.actualDso)}</td>
      <td className={CELL}>{formatDays(tc, e.actualDpo)}</td>
      {e.canEdit ? (
        <>
          <td className="px-3 py-2">
            <Select
              value={mode}
              aria-label={t('treasuryPlan.delays.modeLabel', { entity: e.name })}
              className="h-8"
              data-testid={`tp-mode-${e.entity}`}
              onChange={(ev) => {
                const next = ev.target.value as DelayMode;
                setMode(next);
                if (next === 'MANUAL' && e.setting.mode === 'ACTUAL') {
                  setDso(scaledToText(e.dso, 1));
                  setDpo(scaledToText(e.dpo, 1));
                }
              }}
            >
              <option value="ACTUAL">{t('treasuryPlan.delays.actual')}</option>
              <option value="MANUAL">{t('treasuryPlan.delays.manual')}</option>
            </Select>
          </td>
          <td className={CELL}>{field(dso, setDso, dsoV, 'dso')}</td>
          <td className={CELL}>{field(dpo, setDpo, dpoV, 'dpo')}</td>
          <td className="px-3 py-2 text-end">
            <Button
              size="sm"
              variant="secondary"
              disabled={!dirty || invalid || save.isPending}
              data-testid={`tp-delay-save-${e.entity}`}
              onClick={commit}
            >
              {t('treasuryPlan.delays.save')}
            </Button>
          </td>
        </>
      ) : (
        <>
          <td className={CELL}>
            {t(`treasuryPlan.delays.${e.setting.mode === 'MANUAL' ? 'manual' : 'actual'}`)}
          </td>
          <td className={CELL}>{formatDays(tc, e.dso)}</td>
          <td className={CELL}>{formatDays(tc, e.dpo)}</td>
          <td />
        </>
      )}
    </tr>
  );
}
