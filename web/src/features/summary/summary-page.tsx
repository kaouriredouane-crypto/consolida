import { Link } from '@tanstack/react-router';
import { ArrowRight, Sparkles } from 'lucide-react';
import { useTranslation } from 'react-i18next';
import { DemoDataBanner } from '@/components/demo-data-banner';
import { DemoGate } from '@/components/demo-gate';
import { Button } from '@/components/ui/button';
import { PageHeader } from '@/components/ui/page-header';
import { renderMessage } from '@/lib/messages';
import { KeyMessages } from './key-messages';
import { KpiGrid } from './kpi-grid';
import { SummarySkeleton } from './skeleton';
import { TopVariances } from './top-variances';
import { WaterfallCard } from './waterfall-card';

/** D01 — Executive summary (DESIGN §7, screen 1; mobile screen 6). */
export function SummaryPage() {
  const { t } = useTranslation();
  return (
    <DemoGate skeleton={<SummarySkeleton />}>
      {(data, lookup) => (
        <div className="mx-auto flex max-w-[1280px] flex-col gap-6">
          <PageHeader
            breadcrumb={[t('nav.groups.steering'), t('nav.home')]}
            title={t('summary.title')}
            subtitle={t('summary.subtitle')}
            actions={
              <Button variant="secondary" asChild>
                <Link to="/pnl">
                  {t('summary.openPnl')}
                  <ArrowRight aria-hidden="true" />
                </Link>
              </Button>
            }
          />
          <DemoDataBanner />
          <p
            data-testid="headline"
            className="flex items-start gap-3 rounded-md border border-border bg-surface px-5 py-4 text-h2 font-semibold text-balance text-text shadow-card"
          >
            <Sparkles className="mt-1 size-5 shrink-0 text-accent" aria-hidden="true" />
            {renderMessage(t, data.summary.headline, lookup)}
          </p>
          <KpiGrid kpis={data.summary.kpis} />
          <KpiGrid kpis={data.summary.kpis} mobile />
          <div className="grid grid-cols-1 gap-6 lg:grid-cols-12">
            <div className="lg:col-span-7" id="waterfall">
              <WaterfallCard summary={data.summary} lookup={lookup} />
            </div>
            <div className="lg:col-span-5">
              <KeyMessages messages={data.summary.keyMessages} lookup={lookup} />
            </div>
          </div>
          <div className="grid grid-cols-1 gap-6 lg:grid-cols-2">
            <TopVariances
              title={t('summary.topUnfavorable')}
              items={data.summary.topUnfavorable}
              lookup={lookup}
              testId="top-unfavorable"
            />
            <TopVariances
              title={t('summary.topFavorable')}
              items={data.summary.topFavorable}
              lookup={lookup}
              testId="top-favorable"
            />
          </div>
        </div>
      )}
    </DemoGate>
  );
}
