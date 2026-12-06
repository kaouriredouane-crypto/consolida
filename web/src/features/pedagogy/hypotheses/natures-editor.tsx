import { Plus, Trash2 } from 'lucide-react';
import type { GroupMode } from '@/backend/generated/GroupMode';
import type { Nature } from '@/backend/generated/Nature';
import { Button } from '@/components/ui/button';
import { Input, Select } from '@/components/ui/field';
import { useCodeT } from '@/lib/i18n-helpers';
import { ScaledInput } from './scaled-input';

interface Props {
  rows: Nature[];
  /** Natures used by an assignment line: they cannot be removed. */
  used: Set<string>;
  disabled: boolean;
  onChange: (rows: Nature[]) => void;
}

/** Catalogue of session natures (CM, TD, TP, Atelier…) and their groups. */
export function NaturesEditor({ rows, used, disabled, onChange }: Props) {
  const { t, tc } = useCodeT();
  const col = (k: string) => tc(`pedagogy.edit.natures.cols.${k}`);
  const set = (i: number, n: Nature) => onChange(rows.map((r, k) => (k === i ? n : r)));
  const inUse = (n: Nature) => used.has(n.code.trim().toLowerCase());
  return (
    <div className="flex flex-col gap-3" data-testid="hyp-natures">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <p className="text-caption text-text-3">{t('pedagogy.edit.natures.help')}</p>
        <Button
          variant="secondary"
          size="sm"
          disabled={disabled || rows.length >= 50}
          data-testid="hyp-natures-add"
          onClick={() => onChange([...rows, { code: '', mode: 'BY_SIZE', size: 30 }])}
        >
          <Plus aria-hidden="true" />
          {t('pedagogy.edit.natures.add')}
        </Button>
      </div>
      <div className="relative overflow-x-auto">
        <table className="w-full min-w-[520px] max-w-2xl text-small">
          <thead className="text-caption uppercase tracking-wide text-text-3">
            <tr>
              <th className="py-2 pe-2 text-start font-medium">{col('code')}</th>
              <th className="px-2 py-2 text-start font-medium">{col('mode')}</th>
              <th className="px-2 py-2 text-start font-medium">{col('size')}</th>
              <th className="py-2 ps-2">
                <span className="sr-only">{t('pedagogy.edit.natures.remove')}</span>
              </th>
            </tr>
          </thead>
          <tbody>
            {rows.map((n, i) => (
              <tr key={i} className="border-t border-border" data-testid={`hyp-nature-${i}`}>
                <td className="py-1.5 pe-2">
                  <Input
                    value={n.code}
                    maxLength={200}
                    disabled={disabled || inUse(n)}
                    title={inUse(n) ? t('pedagogy.edit.natures.inUse') : undefined}
                    aria-label={`${col('code')} — #${i + 1}`}
                    className="h-8 w-32"
                    onChange={(e) => set(i, { ...n, code: e.target.value })}
                  />
                </td>
                <td className="px-2 py-1.5">
                  <Select
                    value={n.mode}
                    disabled={disabled}
                    aria-label={`${col('mode')} — ${n.code}`}
                    className="h-8 w-44"
                    onChange={(e) => set(i, { ...n, mode: e.target.value as GroupMode })}
                  >
                    {(['WHOLE', 'BY_SIZE'] as const).map((m) => (
                      <option key={m} value={m}>
                        {tc(`pedagogy.edit.natures.modes.${m}`)}
                      </option>
                    ))}
                  </Select>
                </td>
                <td className="px-2 py-1.5">
                  <ScaledInput
                    value={n.size}
                    unit="int"
                    label={`${col('size')} — ${n.code}`}
                    disabled={disabled || n.mode === 'WHOLE'}
                    className="w-20"
                    onChange={(v) => set(i, { ...n, size: v })}
                  />
                </td>
                <td className="py-1.5 ps-2 text-end">
                  <Button
                    variant="ghost"
                    size="icon"
                    disabled={disabled || inUse(n)}
                    title={inUse(n) ? t('pedagogy.edit.natures.inUse') : undefined}
                    aria-label={`${t('pedagogy.edit.natures.remove')} — ${n.code}`}
                    onClick={() => onChange(rows.filter((_, k) => k !== i))}
                  >
                    <Trash2 aria-hidden="true" />
                  </Button>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </div>
  );
}
