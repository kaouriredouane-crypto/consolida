import { Bell, Command, PanelRight, Trash2 } from 'lucide-react';
import { useState } from 'react';
import { usePalette } from '@/components/command-palette';
import { Button } from '@/components/ui/button';
import { EmptyState } from '@/components/ui/empty-state';
import { Field, Input, Select } from '@/components/ui/field';
import { SidePanel } from '@/components/ui/side-panel';
import { Skeleton } from '@/components/ui/skeleton';
import { StatusChip } from '@/components/ui/status-chip';
import { Stepper } from '@/components/ui/stepper';
import { useToasts } from '@/components/ui/toast';
import { VarianceChip } from '@/components/ui/variance';
import { useCodeT } from '@/lib/i18n-helpers';

function Block({ title, children }: { title: string; children: React.ReactNode }) {
  return (
    <div className="rounded-md border border-border bg-surface p-5 shadow-card">
      <h3 className="caption-label mb-4 text-text-3">{title}</h3>
      {children}
    </div>
  );
}

export function ComponentsSection() {
  const { t, tc } = useCodeT();
  const push = useToasts((s) => s.push);
  const openPalette = usePalette((s) => s.setOpen);
  const [panel, setPanel] = useState(false);
  return (
    <section aria-labelledby="sg-components" className="flex flex-col gap-4">
      <h2 id="sg-components" className="text-h2 font-semibold">
        {t('styleguide.components')}
      </h2>
      <div className="grid grid-cols-1 gap-4 lg:grid-cols-3">
        <Block title={t('styleguide.buttons')}>
          <div className="flex flex-wrap gap-2">
            <Button>{t('styleguide.primary')}</Button>
            <Button variant="secondary">{t('styleguide.secondary')}</Button>
            <Button variant="ghost">{t('styleguide.ghost')}</Button>
            <Button variant="destructive">
              <Trash2 aria-hidden="true" />
              {t('styleguide.destructive')}
            </Button>
            <Button size="sm">{t('styleguide.primary')}</Button>
            <Button size="sm" variant="secondary" disabled>
              {t('styleguide.secondary')}
            </Button>
          </div>
        </Block>
        <Block title={t('styleguide.fields')}>
          <div className="flex flex-col gap-4">
            <Field label={t('styleguide.fieldLabel')} help={t('styleguide.fieldHelp')}>
              {(p) => (
                <Input
                  id={p.id}
                  aria-describedby={p.describedBy}
                  defaultValue="50 000"
                  className="text-end tabular"
                />
              )}
            </Field>
            <Field label={t('styleguide.fieldLabel')} error={t('styleguide.fieldError')}>
              {(p) => (
                <Input
                  id={p.id}
                  aria-describedby={p.describedBy}
                  invalid={p.invalid}
                  defaultValue="-12"
                  className="text-end tabular"
                />
              )}
            </Field>
            <Select aria-label={t('filters.unit')} defaultValue="kMAD">
              {(['MAD', 'kMAD', 'MMAD'] as const).map((u) => (
                <option key={u} value={u}>
                  {tc(`units.${u}`)}
                </option>
              ))}
            </Select>
          </div>
        </Block>
        <Block title={t('styleguide.chips')}>
          <div className="flex flex-wrap gap-2">
            <StatusChip>{t('styleguide.status.draft')}</StatusChip>
            <StatusChip tone="accent">{t('styleguide.status.submitted')}</StatusChip>
            <StatusChip tone="positive">{t('styleguide.status.validated')}</StatusChip>
            <StatusChip tone="locked">{t('styleguide.status.locked')}</StatusChip>
          </div>
          <div className="mt-4 flex flex-wrap gap-2">
            <VarianceChip favorable up>
              +2,4 M MAD · +1,1 %
            </VarianceChip>
            <VarianceChip favorable={false} up>
              +1,6 M MAD · +1,9 %
            </VarianceChip>
            <VarianceChip favorable={false} up={false}>
              −648 MAD · −1,6 %
            </VarianceChip>
          </div>
          <div className="mt-5">
            <Stepper
              label={t('import.title')}
              steps={['1', '2', '3'].map((s) => tc(`import.steps.${s}`))}
              current={1}
            />
          </div>
        </Block>
        <Block title={t('styleguide.feedback')}>
          <div className="flex flex-col gap-2">
            <Button
              variant="secondary"
              onClick={() => push({ text: t('styleguide.toastText'), actionLabel: t('import.mapping.undo') })}
            >
              <Bell aria-hidden="true" />
              {t('styleguide.showToast')}
            </Button>
            <Button variant="secondary" onClick={() => setPanel(true)}>
              <PanelRight aria-hidden="true" />
              {t('styleguide.openPanel')}
            </Button>
            <Button variant="secondary" onClick={() => openPalette(true)}>
              <Command aria-hidden="true" />
              {t('styleguide.openPalette')}
            </Button>
          </div>
          <div className="mt-5 flex flex-col gap-2" aria-hidden="true">
            <Skeleton className="h-4 w-2/3" />
            <Skeleton className="h-4 w-full" />
            <Skeleton className="h-4 w-5/6" />
          </div>
        </Block>
        <div className="rounded-md border border-border bg-surface shadow-card lg:col-span-2">
          <EmptyState
            title={t('states.emptyTitle')}
            body={t('states.emptyBody')}
            action={<Button>{t('states.emptyAction')}</Button>}
          />
        </div>
      </div>
      <SidePanel
        open={panel}
        onOpenChange={setPanel}
        title={t('styleguide.openPanel')}
        description={t('styleguide.panelText')}
      >
        <p className="text-body text-text-2">{t('styleguide.panelText')}</p>
      </SidePanel>
    </section>
  );
}
