import { Pencil, Trash2 } from 'lucide-react';
import type { AnalyticOption } from '@/backend/generated/AnalyticOption';
import type { AnalyticRule } from '@/backend/generated/AnalyticRule';
import { Button } from '@/components/ui/button';
import { StatusChip } from '@/components/ui/status-chip';
import { formatBps } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';

interface Props {
  rules: AnalyticRule[];
  keys: AnalyticOption[];
  disabled: boolean;
  onEdit: (index: number) => void;
  onRemove: (index: number) => void;
  onToggle: (index: number) => void;
}

/** The rules of the entity; the most precise one applies to each amount. */
export function RulesTable({ rules, keys, disabled, onEdit, onRemove, onToggle }: Props) {
  const { t, tc } = useCodeT();
  const target = (r: AnalyticRule) =>
    r.method === 'KEY'
      ? t('analytic.rules.byKey', { key: keys.find((k) => k.code === r.key)?.name ?? r.key ?? '' })
      : r.shares.map((s) => `${s.bu} ${formatBps(s.bps)}`).join(' · ');
  const pattern = (r: AnalyticRule) =>
    r.scope === 'NATURE' ? tc(`analytic.nature.${r.pattern || 'ALL'}`) : r.pattern;
  return (
    <div className="overflow-x-auto rounded-md border border-border bg-surface shadow-card">
      <table className="w-full min-w-[44rem] text-small" data-testid="an-rules">
        <caption className="sr-only">{t('analytic.rules.caption')}</caption>
        <thead className="text-caption text-text-3">
          <tr>
            {['code', 'scope', 'pattern', 'target', 'status'].map((k) => (
              <th key={k} scope="col" className="px-3 py-2 text-start font-medium">
                {tc(`analytic.rules.${k}`)}
              </th>
            ))}
            <th scope="col" className="w-20" />
          </tr>
        </thead>
        <tbody>
          {rules.map((r, i) => (
            <tr
              key={r.code}
              className="border-t border-border hover:bg-surface-2"
              data-testid={`an-rule-${r.code}`}
            >
              <th scope="row" className="px-3 py-2 text-start font-normal">
                <span className="font-medium text-text">{r.code}</span>
                {r.label ? <span className="block text-caption text-text-3">{r.label}</span> : null}
              </th>
              <td className="px-3 py-2 text-text-2">{tc(`analytic.scope.${r.scope}`)}</td>
              <td className="px-3 py-2 tabular">{pattern(r)}</td>
              <td className="px-3 py-2 text-text-2">{target(r)}</td>
              <td className="px-3 py-2">
                <button
                  type="button"
                  disabled={disabled}
                  aria-pressed={r.active}
                  aria-label={t('analytic.rules.toggle', { code: r.code })}
                  onClick={() => onToggle(i)}
                  className="rounded-full disabled:cursor-default"
                >
                  <StatusChip tone={r.active ? 'positive' : 'neutral'}>
                    {r.active ? t('analytic.rules.active') : t('analytic.rules.inactive')}
                  </StatusChip>
                </button>
              </td>
              <td className="px-2 py-1 text-end whitespace-nowrap">
                {disabled ? null : (
                  <>
                    <Button
                      variant="ghost"
                      size="icon"
                      aria-label={t('analytic.rules.edit', { code: r.code })}
                      onClick={() => onEdit(i)}
                      data-testid={`an-edit-${r.code}`}
                    >
                      <Pencil />
                    </Button>
                    <Button
                      variant="ghost"
                      size="icon"
                      aria-label={t('analytic.rules.remove', { code: r.code })}
                      onClick={() => onRemove(i)}
                      data-testid={`an-remove-${r.code}`}
                    >
                      <Trash2 />
                    </Button>
                  </>
                )}
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}
