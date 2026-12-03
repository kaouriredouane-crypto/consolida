import { useState } from 'react';
import { PageHeader } from '@/components/ui/page-header';
import { SegmentedControl } from '@/components/ui/segmented-control';
import { useCodeT } from '@/lib/i18n-helpers';
import { useSettings } from '../settings/use-settings';
import { ImportHistory } from './history/history';
import { ImportWizard } from './wizard/wizard';

type Tab = 'wizard' | 'history';

/** Import of budget, actuals and landing figures (PRD §4.3, DESIGN §7 screen 2). */
export function ImportPage() {
  const { t } = useCodeT();
  const [tab, setTab] = useState<Tab>('wizard');
  const currency = useSettings().data?.holding.currency ?? 'MAD';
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
            ]}
          />
        }
      />
      {tab === 'wizard' ? (
        <ImportWizard onHistory={() => setTab('history')} />
      ) : (
        <ImportHistory currency={currency} onNew={() => setTab('wizard')} />
      )}
    </div>
  );
}
