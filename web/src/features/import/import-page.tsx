import { useState } from 'react';
import { PageHeader } from '@/components/ui/page-header';
import { SegmentedControl } from '@/components/ui/segmented-control';
import { useCodeT } from '@/lib/i18n-helpers';
import { useSettings } from '../settings/use-settings';
import { ImportHistory } from './history/history';
import { KindPicker } from './kind-picker';
import { ImportProfiles } from './profiles/profiles';
import { TableImport } from './table/table-import';
import { isTableKind, useWizard } from './wizard/store';
import { ImportWizard } from './wizard/wizard';

type Tab = 'wizard' | 'history' | 'profiles';

/** Import of figures and reference tables (PRD §4.3, DESIGN §7 screen 2). */
export function ImportPage() {
  const { t } = useCodeT();
  const [tab, setTab] = useState<Tab>('wizard');
  const kind = useWizard((s) => s.kind);
  const currency = useSettings().data?.holding.currency ?? 'MAD';
  const toHistory = () => setTab('history');
  return (
    <div className="mx-auto flex max-w-[1280px] flex-col gap-6">
      <PageHeader
        breadcrumb={[t('nav.groups.data'), t('nav.import')]}
        title={t('import.title')}
        subtitle={t('import.subtitle')}
        actions={
          <SegmentedControl
            label={t('import.tabs.label')}
            value={tab}
            onChange={setTab}
            testId="import-tabs"
            options={[
              { value: 'wizard', label: t('import.tabs.wizard') },
              { value: 'history', label: t('import.tabs.history') },
              { value: 'profiles', label: t('import.tabs.profiles') },
            ]}
          />
        }
      />
      {tab === 'wizard' ? (
        <>
          <KindPicker />
          {isTableKind(kind) ? (
            <TableImport key={kind} kind={kind} onHistory={toHistory} />
          ) : (
            <ImportWizard onHistory={toHistory} />
          )}
        </>
      ) : null}
      {tab === 'history' ? <ImportHistory currency={currency} onNew={() => setTab('wizard')} /> : null}
      {tab === 'profiles' ? <ImportProfiles /> : null}
    </div>
  );
}
