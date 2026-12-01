import { DemoGate } from '@/components/demo-gate';
import { PageHeader } from '@/components/ui/page-header';
import { Skeleton } from '@/components/ui/skeleton';
import { useCodeT } from '@/lib/i18n-helpers';
import { AccentSection } from './accent-section';
import { ChartsSection } from './charts-section';
import { ComponentsSection } from './components-section';
import { TokensSection } from './tokens-section';

/** Internal design-system page: every token and component (phase 0 bis). */
export function StyleguidePage() {
  const { t } = useCodeT();
  return (
    <div className="mx-auto flex max-w-[1280px] flex-col gap-6">
      <PageHeader
        breadcrumb={[t('nav.groups.settings'), t('nav.styleguide')]}
        title={t('styleguide.title')}
        subtitle={t('styleguide.subtitle')}
      />
      <AccentSection />
      <TokensSection />
      <ComponentsSection />
      <DemoGate skeleton={<Skeleton className="h-96 rounded-md" />}>
        {(data, lookup) => <ChartsSection data={data} lookup={lookup} />}
      </DemoGate>
    </div>
  );
}
