import type { SettingsView } from '@/backend/generated/SettingsView';
import { Select } from '@/components/ui/field';
import type { Labels } from '@/features/consolidation/use-consolidation';
import { useCodeT } from '@/lib/i18n-helpers';

interface Props {
  view: SettingsView;
  labels: Labels;
  value: string;
  onChange: (line: string) => void;
}

/** Families (`F:…`) then accounts (`A:…`) of the group chart of accounts. */
export function LinePicker({ view, labels, value, onChange }: Props) {
  const { t } = useCodeT();
  const accounts = [...view.settings.accounts].sort(
    (a, b) => a.sort - b.sort || a.code.localeCompare(b.code),
  );
  const families = [...new Set(accounts.map((a) => a.family))];
  return (
    <label className="flex min-w-0 flex-wrap items-center gap-2 text-small text-text-2">
      {t('lines.line')}
      <Select
        value={value}
        onChange={(e) => onChange(e.target.value)}
        className="w-auto min-w-64 max-w-full"
        data-testid="lines-select"
      >
        <optgroup label={t('lines.families')}>
          {families.map((f) => (
            <option key={f} value={`F:${f}`}>
              {labels.family(f)}
            </option>
          ))}
        </optgroup>
        <optgroup label={t('lines.accounts')}>
          {accounts.map((a) => (
            <option key={a.code} value={`A:${a.code}`}>
              {labels.account(a.code)}
            </option>
          ))}
        </optgroup>
      </Select>
    </label>
  );
}
