import type { Account } from '@/backend/generated/Account';
import { Download } from 'lucide-react';
import { useState } from 'react';
import { StatusChip } from '@/components/ui/status-chip';
import { useCodeT } from '@/lib/i18n-helpers';
import { Button } from '@/components/ui/button';
import { SidePanel } from '@/components/ui/side-panel';
import type { FieldSpec } from './record-fields';
import { RecordSection } from './record-section';
import { FAMILIES, useOptions, type SettingsData } from './settings-data';
import { ChartTemplates } from './chart-templates';

/** Accounts in tree order: each parent followed by its children. */
export function treeOrder(accounts: Account[]): Account[] {
  const byParent = new Map<string | null, Account[]>();
  const codes = new Set(accounts.map((a) => a.code));
  for (const a of accounts) {
    const parent = a.parent && codes.has(a.parent) ? a.parent : null;
    byParent.set(parent, [...(byParent.get(parent) ?? []), a]);
  }
  const out: Account[] = [];
  const walk = (parent: string | null) => {
    const children = [...(byParent.get(parent) ?? [])].sort(
      (x, y) => x.sort - y.sort || x.code.localeCompare(y.code),
    );
    for (const c of children) {
      out.push(c);
      walk(c.code);
    }
  };
  walk(null);
  return out;
}

/** Group chart of accounts (EX-P10, EX-P11). */
export function AccountsSection(data: SettingsData) {
  const { t, tc } = useCodeT();
  const { accounts, codes, drivers, en } = useOptions(data);
  const [templatesOpen, setTemplatesOpen] = useState(false);
  const fields: FieldSpec<Account>[] = [
    { name: 'code', label: t('settings.fields.code'), type: 'text', maxLength: 20, locked: true, mono: true },
    {
      name: 'parent',
      label: t('settings.fields.parent'),
      type: 'select',
      options: accounts,
      optional: true,
      emptyLabel: t('settings.fields.root'),
    },
    { name: 'labelFr', label: t('settings.fields.labelFr'), type: 'text' },
    { name: 'labelEn', label: t('settings.fields.labelEn'), type: 'text' },
    {
      name: 'nature',
      label: t('settings.fields.nature'),
      type: 'select',
      options: codes('settings.natures', ['PRODUIT', 'CHARGE']),
    },
    {
      name: 'family',
      label: t('settings.fields.family'),
      type: 'select',
      options: codes('families', FAMILIES),
    },
    {
      name: 'cgncRef',
      label: t('settings.fields.cgnc'),
      type: 'text',
      maxLength: 20,
      optional: true,
      mono: true,
    },
    {
      name: 'driver',
      label: t('settings.accounts.driver'),
      type: 'select',
      options: drivers,
      optional: true,
      emptyLabel: t('settings.accounts.noDriver'),
      help: t('settings.accounts.driverHelp'),
    },
    { name: 'sort', label: t('settings.fields.sort'), type: 'int', min: 0 },
  ];
  return (
    <>
      <RecordSection<Account>
        id="accounts"
        kind="ACCOUNT"
        rows={treeOrder(data.view.settings.accounts)}
        keyOf={(a) => a.code}
        canEdit={data.canEdit}
        fields={fields}
        minWidth={760}
        blank={() => ({
          code: '',
          parent: null,
          level: 1,
          labelFr: '',
          labelEn: '',
          nature: 'CHARGE',
          family: 'EXTERNAL',
          cgncRef: null,
          driver: null,
          sort: (data.view.settings.accounts.at(-1)?.sort ?? 0) + 10,
        })}
        toolbar={
          <Button variant="secondary" onClick={() => setTemplatesOpen(true)} data-testid="accounts-templates">
            <Download aria-hidden="true" />
            {t('settings.accounts.templates')}
          </Button>
        }
        columns={[
          {
            key: 'code',
            header: t('settings.fields.code'),
            cell: (a) => (
              <span
                className="flex items-center gap-2"
                style={{ paddingInlineStart: `${(a.level - 1) * 20}px` }}
              >
                <span className={a.level === 1 ? 'font-mono font-semibold' : 'font-mono font-normal'}>
                  {a.code}
                </span>
              </span>
            ),
          },
          {
            key: 'label',
            header: t('settings.fields.label'),
            cell: (a) => (
              <span className={a.level === 1 ? 'font-semibold' : ''}>{en ? a.labelEn : a.labelFr}</span>
            ),
          },
          {
            key: 'nature',
            header: t('settings.fields.nature'),
            cell: (a) => (
              <StatusChip tone={a.nature === 'PRODUIT' ? 'positive' : 'neutral'}>
                {tc(`settings.natures.${a.nature}`)}
              </StatusChip>
            ),
          },
          {
            key: 'family',
            header: t('settings.fields.family'),
            cell: (a) => tc(`families.${a.family}`),
            className: 'text-text-2',
          },
          {
            key: 'cgnc',
            header: t('settings.fields.cgnc'),
            cell: (a) => a.cgncRef ?? '—',
            className: 'font-mono text-text-2',
          },
        ]}
      />
      <SidePanel
        open={templatesOpen}
        onOpenChange={setTemplatesOpen}
        title={t('settings.accounts.templates')}
      >
        <ChartTemplates
          key={String(templatesOpen)}
          structure={data.structure}
          testId="accounts-templates-panel"
        />
      </SidePanel>
    </>
  );
}
