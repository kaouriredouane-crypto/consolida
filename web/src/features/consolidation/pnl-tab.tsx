import { ChevronRight } from 'lucide-react';
import { Fragment, useMemo, useState } from 'react';
import type { ConsolidationRequest } from '@/backend/generated/ConsolidationRequest';
import type { ResultCube } from '@/backend/generated/ResultCube';
import type { SettingsView } from '@/backend/generated/SettingsView';
import { cn } from '@/lib/cn';
import { formatAmount, formatCents, type Unit } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { SYSTEM_LINES, type Labels } from './use-consolidation';

/** Opaque warning tint (the first column is sticky over the others). */
const TINT =
  'bg-[linear-gradient(color-mix(in_srgb,var(--warning)_9%,transparent),color-mix(in_srgb,var(--warning)_9%,transparent))]';

/** A clicked figure: the query it belongs to, the version and the cell key. */
export interface CellRef {
  query: ConsolidationRequest;
  version: string;
  key: string[];
  label: string;
}

interface PnlTabProps {
  view: SettingsView;
  labels: Labels;
  unit: Unit;
  families: { query: ConsolidationRequest; cube: ResultCube };
  accounts: { query: ConsolidationRequest; cube: ResultCube };
  onDrill: (cell: CellRef) => void;
}

function Figure({
  cents,
  unit,
  label,
  onClick,
}: {
  cents: number;
  unit: Unit;
  label: string;
  onClick?: () => void;
}) {
  const text = formatAmount(cents, unit);
  const cls = cn('tabular text-end', cents < 0 && 'text-text-2');
  if (!onClick) return <span className={cls}>{text}</span>;
  return (
    <button
      type="button"
      onClick={onClick}
      title={formatCents(cents)}
      className={cn(
        cls,
        'w-full rounded-xs px-1 hover:bg-accent-soft hover:text-accent focus-visible:outline-2 focus-visible:outline-accent',
      )}
    >
      <span className="sr-only">{label}, </span>
      {text}
    </button>
  );
}

/** Income statement by family and account, one column per version. */
export function PnlTab({ view, labels, unit, families, accounts, onDrill }: PnlTabProps) {
  const { t } = useCodeT();
  const [open, setOpen] = useState<Set<string>>(() => new Set());
  const versions = families.cube.versions;

  // Display order only: the chart of accounts order, system lines last.
  const rows = useMemo(() => {
    const sort = new Map(view.settings.accounts.map((a) => [a.code, a.sort]));
    const rank = (code: string, fallback: number) => sort.get(code) ?? fallback;
    const children = new Map<string, { code: string; values: number[] }[]>();
    for (const c of accounts.cube.cells) {
      const [family = '', account = ''] = c.key;
      const list = children.get(family) ?? [];
      list.push({ code: account, values: c.values });
      children.set(family, list);
    }
    for (const list of children.values()) list.sort((a, b) => rank(a.code, 1e9) - rank(b.code, 1e9));
    const first = (family: string) => {
      const idx = (SYSTEM_LINES as readonly string[]).indexOf(family);
      return idx >= 0 ? 2e9 + idx : rank(children.get(family)?.[0]?.code ?? '', 1e9);
    };
    return families.cube.cells
      .map((c) => ({ code: c.key[0] ?? '', values: c.values, children: children.get(c.key[0] ?? '') ?? [] }))
      .sort((a, b) => first(a.code) - first(b.code));
  }, [view, families, accounts]);

  const toggle = (code: string) =>
    setOpen((prev) => {
      const next = new Set(prev);
      if (next.has(code)) next.delete(code);
      else next.add(code);
      return next;
    });

  return (
    <div className="relative overflow-x-auto rounded-md border border-border bg-surface shadow-card">
      <table className="w-full border-collapse sm:min-w-[560px] text-body" data-testid="conso-pnl">
        <caption className="sr-only">{t('consolidation.tabs.pnl')}</caption>
        <thead>
          <tr className="border-b border-border text-small text-text-3">
            <th
              scope="col"
              className="sticky start-0 bg-surface min-w-[10rem] px-4 py-3 text-start font-medium"
            >
              {t('common.account')}
            </th>
            {versions.map((v) => (
              <th key={v} scope="col" className="px-4 py-3 text-end font-medium">
                <span className="block text-text">{v}</span>
                <span className="block text-caption font-normal">{labels.version(v)}</span>
              </th>
            ))}
          </tr>
        </thead>
        <tbody>
          {rows.map((f) => {
            const expanded = open.has(f.code);
            const name = labels.family(f.code);
            const system = (SYSTEM_LINES as readonly string[]).includes(f.code);
            return (
              <Fragment key={f.code}>
                <tr className="border-b border-border" data-testid={`conso-family-${f.code}`}>
                  <th
                    scope="row"
                    className={cn(
                      'sticky start-0 bg-surface px-4 py-2 text-start font-semibold',
                      system && TINT,
                    )}
                  >
                    {f.children.length > 0 && !system ? (
                      <button
                        type="button"
                        aria-expanded={expanded}
                        onClick={() => toggle(f.code)}
                        className="inline-flex items-center gap-1.5 rounded-xs focus-visible:outline-2 focus-visible:outline-accent"
                      >
                        <ChevronRight
                          aria-hidden="true"
                          className={cn(
                            'size-4 transition-transform duration-150 rtl:-scale-x-100',
                            expanded && 'rotate-90 rtl:-rotate-90',
                          )}
                        />
                        {name}
                      </button>
                    ) : (
                      <span className="ps-5">{name}</span>
                    )}
                  </th>
                  {versions.map((v, i) => (
                    <td key={v} className={cn('px-3 py-2 font-semibold', system && TINT)}>
                      <Figure
                        cents={f.values[i] ?? 0}
                        unit={unit}
                        label={`${name}, ${v}`}
                        onClick={() =>
                          onDrill({ query: families.query, version: v, key: [f.code], label: name })
                        }
                      />
                    </td>
                  ))}
                </tr>
                {expanded && !system
                  ? f.children.map((a) => {
                      const label = labels.account(a.code);
                      return (
                        <tr key={a.code} className="border-b border-border/60 text-text-2">
                          <th
                            scope="row"
                            className="sticky start-0 bg-surface px-4 py-1.5 ps-11 text-start font-normal"
                          >
                            {label}
                          </th>
                          {versions.map((v, i) => (
                            <td key={v} className="px-3 py-1.5">
                              <Figure
                                cents={a.values[i] ?? 0}
                                unit={unit}
                                label={`${label}, ${v}`}
                                onClick={() =>
                                  onDrill({ query: accounts.query, version: v, key: [f.code, a.code], label })
                                }
                              />
                            </td>
                          ))}
                        </tr>
                      );
                    })
                  : null}
              </Fragment>
            );
          })}
        </tbody>
        <tfoot>
          <tr className="border-t-2 border-text" data-testid="conso-total">
            <th scope="row" className="sticky start-0 bg-surface px-4 py-3 text-start font-semibold">
              {t('consolidation.result')}
            </th>
            {versions.map((v, i) => (
              <td key={v} className="px-4 py-3 text-end text-h3 font-semibold">
                <Figure
                  cents={families.cube.totals[i] ?? 0}
                  unit={unit}
                  label={`${t('consolidation.result')}, ${v}`}
                />
              </td>
            ))}
          </tr>
        </tfoot>
      </table>
    </div>
  );
}
