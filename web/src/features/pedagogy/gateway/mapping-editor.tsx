import type { Account } from '@/backend/generated/Account';
import type { GatewayMapping } from '@/backend/generated/GatewayMapping';
import type { TuitionFee } from '@/backend/generated/TuitionFee';
import { Select } from '@/components/ui/field';
import { useCodeT } from '@/lib/i18n-helpers';

interface Props {
  mapping: GatewayMapping[];
  accounts: Account[];
  disabled: boolean;
  onChange: (mapping: GatewayMapping[]) => void;
}

/** Account of the full budget that receives each category (EX-PE80). */
export function MappingEditor({ mapping, accounts, disabled, onChange }: Props) {
  const { t, tc, locale } = useCodeT();
  const en = locale.startsWith('en');
  const leaves = accounts.filter((a) => !accounts.some((b) => b.parent === a.code));
  return (
    <div className="flex flex-col gap-3" data-testid="gateway-mapping">
      {mapping.map((m, i) => (
        <label
          key={m.category}
          className="grid grid-cols-1 items-center gap-1.5 sm:grid-cols-[1fr_1.4fr] sm:gap-3"
        >
          <span className="text-small text-text">{tc(`pedagogy.bridge.categories.${m.category}`)}</span>
          <Select
            value={m.account ?? ''}
            disabled={disabled}
            data-testid={`gateway-account-${m.category}`}
            onChange={(e) =>
              onChange(mapping.map((x, k) => (k === i ? { ...x, account: e.target.value || null } : x)))
            }
          >
            <option value="">{t('pedagogy.bridge.unmapped')}</option>
            {leaves.map((a) => (
              <option key={a.code} value={a.code}>
                {a.code} · {en ? a.labelEn : a.labelFr}
              </option>
            ))}
          </Select>
        </label>
      ))}
    </div>
  );
}

interface FeesProps {
  fees: TuitionFee[];
  disabled: boolean;
  onChange: (fees: TuitionFee[]) => void;
}

/** Annual tuition fee per student of each program, in MAD (statistical). */
export function TuitionEditor({ fees, disabled, onChange }: FeesProps) {
  const { t } = useCodeT();
  return (
    <div className="flex flex-col gap-3" data-testid="gateway-tuition">
      {fees.map((f, i) => (
        <label key={f.program} className="grid grid-cols-[1fr_auto] items-center gap-3">
          <span className="text-small text-text">{f.program}</span>
          <span className="flex items-center gap-2">
            <input
              type="number"
              inputMode="numeric"
              min={0}
              step={1000}
              value={Math.round(f.cents / 100)}
              disabled={disabled}
              aria-label={t('pedagogy.bridge.feeOf', { program: f.program })}
              onChange={(e) => {
                const mad = Math.max(0, Math.min(10_000_000, Math.trunc(Number(e.target.value) || 0)));
                onChange(fees.map((x, k) => (k === i ? { ...x, cents: mad * 100 } : x)));
              }}
              className="h-9 w-32 rounded-sm border border-border bg-surface px-3 text-right tabular hover:border-text-3 focus-visible:border-accent disabled:opacity-60"
            />
            <span className="text-caption text-text-3">MAD</span>
          </span>
        </label>
      ))}
    </div>
  );
}
