import {
  Activity,
  Building2,
  BookCheck,
  ContactRound,
  CalendarClock,
  Coins,
  Factory,
  HardHat,
  Landmark,
  Network,
  ReceiptText,
  Workflow,
} from 'lucide-react';
import type { LucideIcon } from 'lucide-react';
import { cn } from '@/lib/cn';
import { useCodeT } from '@/lib/i18n-helpers';
import { TemplateButton } from './templates/template-button';
import { IMPORT_KINDS, useWizard, type ImportKind } from './wizard/store';
import { discardImport } from './wizard/use-import';

const ICONS: Record<ImportKind, LucideIcon> = {
  AMOUNTS: Coins,
  DRIVERS: Activity,
  RATES: Landmark,
  ENTITIES: Building2,
  BUS: Network,
  ASSETS: Factory,
  INVESTMENTS: HardHat,
  RECEIVABLES: ReceiptText,
  AGED_RECEIVABLES: CalendarClock,
  PARTICIPATIONS: Workflow,
  LEASES: BookCheck,
  EMPLOYEES: ContactRound,
};

/** What is imported, and its standard Excel template (EX-I13). */
export function KindPicker() {
  const { t, tc } = useCodeT();
  const kind = useWizard((s) => s.kind);
  const choose = async (k: ImportKind) => {
    if (k === kind) return;
    await discardImport();
    useWizard.getState().setKind(k);
  };
  return (
    <div className="flex flex-col gap-3">
      <fieldset>
        <legend className="mb-2 text-small font-medium">{t('import.kinds.label')}</legend>
        <div
          className="grid grid-cols-1 gap-2 sm:grid-cols-2 lg:grid-cols-3"
          role="radiogroup"
          data-testid="import-kinds"
        >
          {IMPORT_KINDS.map((k) => {
            const Icon = ICONS[k];
            const active = k === kind;
            return (
              <label
                key={k}
                className={cn(
                  'flex cursor-pointer items-start gap-3 rounded-md border px-3 py-2.5 transition-colors',
                  'focus-within:ring-2 focus-within:ring-accent/40',
                  active ? 'border-accent bg-accent-soft' : 'border-border bg-surface hover:bg-surface-2',
                )}
              >
                <input
                  type="radio"
                  name="import-kind"
                  className="sr-only"
                  checked={active}
                  onChange={() => void choose(k)}
                  data-testid={`import-kind-${k}`}
                />
                <Icon
                  className={cn('mt-0.5 size-4 shrink-0', active ? 'text-accent' : 'text-text-3')}
                  aria-hidden="true"
                />
                <span className="min-w-0">
                  <span className={cn('block text-small font-medium', active && 'text-accent')}>
                    {tc(`import.kinds.${k}.title`)}
                  </span>
                  <span className="block text-caption text-text-2">{tc(`import.kinds.${k}.short`)}</span>
                </span>
              </label>
            );
          })}
        </div>
      </fieldset>
      <div className="flex flex-wrap items-center justify-between gap-3">
        <p className="text-small text-text-2">{t('import.templates.hint')}</p>
        <TemplateButton kind={kind} />
      </div>
    </div>
  );
}
