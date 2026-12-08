import { useState } from 'react';
import type { Account } from '@/backend/generated/Account';
import type { AnalyticOption } from '@/backend/generated/AnalyticOption';
import type { AnalyticRule } from '@/backend/generated/AnalyticRule';
import type { RuleMethod } from '@/backend/generated/RuleMethod';
import type { RuleScope } from '@/backend/generated/RuleScope';
import { Field, Input, Select } from '@/components/ui/field';
import { FormDialog } from '@/components/ui/form-dialog';
import { ScaledInput } from '@/features/pedagogy/hypotheses/scaled-input';
import { useCodeT } from '@/lib/i18n-helpers';

const SCOPES: RuleScope[] = ['SUB_ACCOUNT', 'ACCOUNT', 'NATURE'];
const NATURES = ['', 'PRODUIT', 'CHARGE'];

export const emptyRule = (code: string): AnalyticRule => ({
  code,
  label: '',
  scope: 'ACCOUNT',
  pattern: '',
  method: 'SHARES',
  shares: [],
  key: null,
  active: true,
});

interface Props {
  open: boolean;
  /** Rule being edited (a new one has no saved code yet). */
  rule: AnalyticRule;
  isNew: boolean;
  accounts: Account[];
  bus: AnalyticOption[];
  keys: AnalyticOption[];
  pending: boolean;
  error: string | null;
  onSubmit: (rule: AnalyticRule) => void;
  onClose: () => void;
}

/**
 * Creates or edits a rule; the checks are done by the core on saving. Mounted
 * for one rule at a time (the page gives it a `key`).
 */
export function RuleDialog(props: Props) {
  const { t, tc, i18n } = useCodeT();
  const [rule, setRule] = useState(props.rule);
  const set = (patch: Partial<AnalyticRule>) => setRule((r) => ({ ...r, ...patch }));
  const share = (bu: string) => rule.shares.find((s) => s.bu === bu)?.bps ?? 0;
  const setShare = (bu: string, bps: number) =>
    set({
      shares: props.bus
        .map((b) => ({ bu: b.code, bps: b.code === bu ? bps : share(b.code) }))
        .filter((s) => s.bps !== 0),
    });
  const label = (a: Account) => `${a.code} · ${i18n.language === 'en' ? a.labelEn : a.labelFr}`;

  const pattern = (id: string) =>
    rule.scope === 'NATURE' ? (
      <Select
        id={id}
        value={rule.pattern}
        data-testid="an-rule-pattern"
        onChange={(e) => set({ pattern: e.target.value })}
      >
        {NATURES.map((n) => (
          <option key={n} value={n}>
            {tc(`analytic.nature.${n || 'ALL'}`)}
          </option>
        ))}
      </Select>
    ) : rule.scope === 'ACCOUNT' ? (
      <Select
        id={id}
        value={rule.pattern}
        data-testid="an-rule-pattern"
        onChange={(e) => set({ pattern: e.target.value })}
      >
        <option value="">{t('analytic.dialog.chooseAccount')}</option>
        {props.accounts.map((a) => (
          <option key={a.code} value={a.code}>
            {label(a)}
          </option>
        ))}
      </Select>
    ) : (
      <Input
        id={id}
        value={rule.pattern}
        inputMode="numeric"
        data-testid="an-rule-pattern"
        onChange={(e) => set({ pattern: e.target.value })}
      />
    );

  return (
    <FormDialog
      open={props.open}
      title={
        props.isNew
          ? t('analytic.dialog.newTitle')
          : t('analytic.dialog.editTitle', { code: props.rule.code })
      }
      body={t('analytic.dialog.body')}
      submitLabel={t('analytic.dialog.submit')}
      cancelLabel={t('settings.cancel')}
      canSubmit={rule.code.trim() !== ''}
      pending={props.pending}
      error={props.error}
      wide
      testId="an-rule-dialog"
      onSubmit={() => props.onSubmit(rule)}
      onCancel={props.onClose}
    >
      <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
        <Field label={t('analytic.dialog.code')}>
          {({ id }) => (
            <Input
              id={id}
              value={rule.code}
              data-testid="an-rule-code"
              onChange={(e) => set({ code: e.target.value })}
            />
          )}
        </Field>
        <Field label={t('analytic.dialog.label')}>
          {({ id }) => <Input id={id} value={rule.label} onChange={(e) => set({ label: e.target.value })} />}
        </Field>
        <Field label={t('analytic.dialog.scope')} help={tc(`analytic.scopeHelp.${rule.scope}`)}>
          {({ id, describedBy }) => (
            <Select
              id={id}
              aria-describedby={describedBy}
              value={rule.scope}
              data-testid="an-rule-scope"
              onChange={(e) => set({ scope: e.target.value as RuleScope, pattern: '' })}
            >
              {SCOPES.map((s) => (
                <option key={s} value={s}>
                  {tc(`analytic.scope.${s}`)}
                </option>
              ))}
            </Select>
          )}
        </Field>
        <Field label={tc(`analytic.patternLabel.${rule.scope}`)}>{({ id }) => pattern(id)}</Field>
        <Field label={t('analytic.dialog.method')}>
          {({ id }) => (
            <Select
              id={id}
              value={rule.method}
              data-testid="an-rule-method"
              onChange={(e) => set({ method: e.target.value as RuleMethod })}
            >
              <option value="SHARES">{t('analytic.method.SHARES')}</option>
              <option value="KEY">{t('analytic.method.KEY')}</option>
            </Select>
          )}
        </Field>
        {rule.method === 'KEY' ? (
          <Field label={t('analytic.dialog.key')} help={t('analytic.dialog.keyHelp')}>
            {({ id, describedBy }) => (
              <Select
                id={id}
                aria-describedby={describedBy}
                value={rule.key ?? ''}
                data-testid="an-rule-key"
                onChange={(e) => set({ key: e.target.value || null })}
              >
                <option value="">{t('analytic.dialog.chooseKey')}</option>
                {props.keys.map((k) => (
                  <option key={k.code} value={k.code}>
                    {k.name} · {tc(`analytic.keyMethod.${k.method}`)}
                  </option>
                ))}
              </Select>
            )}
          </Field>
        ) : null}
      </div>
      {rule.method === 'SHARES' ? (
        <fieldset className="mt-4 flex flex-col gap-2">
          <legend className="text-small font-medium text-text">{t('analytic.dialog.shares')}</legend>
          <p className="text-caption text-text-2">{t('analytic.dialog.sharesHelp')}</p>
          <div className="grid grid-cols-1 gap-2 sm:grid-cols-2">
            {props.bus.map((b) => (
              <label key={b.code} className="flex items-center justify-between gap-3 text-small">
                <span className="min-w-0 truncate">
                  <span className="tabular text-text-3">{b.code}</span> {b.name}
                </span>
                <span className="flex items-center gap-1">
                  <ScaledInput
                    value={share(b.code)}
                    unit="money"
                    label={`${t('analytic.dialog.share')} — ${b.code}`}
                    onChange={(v) => setShare(b.code, v)}
                    className="w-24"
                    testId={`an-share-${b.code}`}
                  />
                  <span className="text-text-3">%</span>
                </span>
              </label>
            ))}
          </div>
        </fieldset>
      ) : null}
      <label className="mt-4 flex items-center gap-2 text-body">
        <input
          type="checkbox"
          className="size-4 accent-[var(--accent)]"
          checked={rule.active}
          onChange={(e) => set({ active: e.target.checked })}
        />
        {t('analytic.dialog.active')}
      </label>
    </FormDialog>
  );
}
