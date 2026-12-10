import { Plus, Trash2 } from 'lucide-react';
import type { Band } from '@/backend/generated/Band';
import type { Hypotheses } from '@/backend/generated/Hypotheses';
import { Button } from '@/components/ui/button';
import { useCodeT } from '@/lib/i18n-helpers';
import { ScaledField } from './scaled-field';

/** Draft of the hypotheses: `null` where the typed value is invalid. */
export type HypoDraft = {
  [K in keyof Omit<Hypotheses, 'scale'>]: number | null;
} & { scale: { upTo: number | null; last: boolean; hours: number | null }[] };

export const toDraft = (h: Hypotheses): HypoDraft => ({
  discountBps: h.discountBps,
  salaryGrowthBps: h.salaryGrowthBps,
  turnoverBps: h.turnoverBps,
  retirementAge: h.retirementAge,
  monthlyHoursX100: h.monthlyHoursX100,
  scale: h.scale.map((b, i) => ({ upTo: b.upToYears, last: i === h.scale.length - 1, hours: b.hoursX100 })),
});

/** Hypotheses for the core, or `null` while a field is invalid or the scale is not increasing. */
export function fromDraft(d: HypoDraft): Hypotheses | null {
  const { discountBps, salaryGrowthBps, turnoverBps, retirementAge, monthlyHoursX100 } = d;
  if (discountBps === null || salaryGrowthBps === null || turnoverBps === null) return null;
  if (retirementAge === null || monthlyHoursX100 === null || d.scale.length === 0) return null;
  const scale: Band[] = [];
  let previous = 0;
  for (const [i, b] of d.scale.entries()) {
    const last = i === d.scale.length - 1;
    if (b.hours === null) return null;
    if (last) {
      scale.push({ upToYears: null, hoursX100: b.hours });
    } else {
      if (b.upTo === null || b.upTo <= previous) return null;
      previous = b.upTo;
      scale.push({ upToYears: b.upTo, hoursX100: b.hours });
    }
  }
  return { discountBps, salaryGrowthBps, turnoverBps, retirementAge, monthlyHoursX100, scale };
}

/** Actuarial hypotheses and the scale of the retirement indemnity (IAS 19). */
export function HypothesesFields(props: {
  draft: HypoDraft;
  disabled: boolean;
  onChange: (d: HypoDraft) => void;
}) {
  const { t } = useCodeT();
  const d = props.draft;
  const set = (patch: Partial<HypoDraft>) => props.onChange({ ...d, ...patch });
  const band = (i: number, patch: Partial<HypoDraft['scale'][number]>) =>
    set({ scale: d.scale.map((b, j) => (j === i ? { ...b, ...patch } : b)) });
  const percent = (key: 'discountBps' | 'salaryGrowthBps' | 'turnoverBps', max: number) => (
    <ScaledField
      label={t(`ifrs.hypotheses.${key}`)}
      error={t('ifrs.hypotheses.invalidRate')}
      value={d[key]}
      scale={2}
      max={max}
      disabled={props.disabled}
      testId={`ifrs-hyp-${key}`}
      onValue={(v) => set({ [key]: v })}
    />
  );
  return (
    <div className="flex flex-col gap-5">
      <div className="grid grid-cols-1 gap-4 sm:grid-cols-2 xl:grid-cols-5">
        {percent('discountBps', 10_000)}
        {percent('salaryGrowthBps', 10_000)}
        {percent('turnoverBps', 9_999)}
        <ScaledField
          label={t('ifrs.hypotheses.retirementAge')}
          error={t('ifrs.hypotheses.invalidAge')}
          value={d.retirementAge}
          scale={0}
          min={50}
          max={75}
          disabled={props.disabled}
          testId="ifrs-hyp-retirementAge"
          onValue={(v) => set({ retirementAge: v })}
        />
        <ScaledField
          label={t('ifrs.hypotheses.monthlyHours')}
          help={t('ifrs.hypotheses.monthlyHoursHelp')}
          error={t('ifrs.hypotheses.invalidHours')}
          value={d.monthlyHoursX100}
          scale={2}
          min={1}
          max={100_000}
          disabled={props.disabled}
          testId="ifrs-hyp-monthlyHours"
          onValue={(v) => set({ monthlyHoursX100: v })}
        />
      </div>
      <fieldset className="flex flex-col gap-3">
        <legend className="text-small font-medium">{t('ifrs.hypotheses.scale')}</legend>
        <p className="text-caption text-text-2">{t('ifrs.hypotheses.scaleHelp')}</p>
        {d.scale.map((b, i) => {
          const last = i === d.scale.length - 1;
          return (
            <div
              key={`${i}-${d.scale.length}`}
              className="grid grid-cols-[1fr_1fr_auto] items-end gap-3"
              data-testid={`ifrs-band-${i}`}
            >
              {last ? (
                <p className="pb-2 text-small text-text-2">{t('ifrs.hypotheses.beyond')}</p>
              ) : (
                <ScaledField
                  label={t('ifrs.hypotheses.upTo')}
                  error={t('ifrs.hypotheses.invalidYears')}
                  value={b.upTo}
                  scale={0}
                  min={1}
                  max={60}
                  disabled={props.disabled}
                  testId={`ifrs-band-upto-${i}`}
                  onValue={(v) => band(i, { upTo: v })}
                />
              )}
              <ScaledField
                label={t('ifrs.hypotheses.hours')}
                error={t('ifrs.hypotheses.invalidHours')}
                value={b.hours}
                scale={2}
                max={100_000}
                disabled={props.disabled}
                testId={`ifrs-band-hours-${i}`}
                onValue={(v) => band(i, { hours: v })}
              />
              <Button
                variant="ghost"
                size="icon"
                disabled={props.disabled || d.scale.length === 1}
                aria-label={t('ifrs.hypotheses.removeBand')}
                onClick={() => set({ scale: d.scale.filter((_, j) => j !== i) })}
              >
                <Trash2 className="size-4" aria-hidden="true" />
              </Button>
            </div>
          );
        })}
        {!props.disabled ? (
          <Button
            variant="secondary"
            className="self-start"
            data-testid="ifrs-band-add"
            onClick={() => {
              const before = d.scale.slice(0, -1);
              const top = before.reduce((m, b) => Math.max(m, b.upTo ?? 0), 0);
              const tail = d.scale[d.scale.length - 1] ?? { upTo: null, last: true, hours: 0 };
              set({ scale: [...before, { upTo: top + 5, last: false, hours: tail.hours }, tail] });
            }}
          >
            <Plus className="size-4" aria-hidden="true" />
            {t('ifrs.hypotheses.addBand')}
          </Button>
        ) : null}
      </fieldset>
    </div>
  );
}
