import { useTranslation } from 'react-i18next';
import { AllocationCard } from './allocation-card';
import { NextStepCard } from './next-step-card';
import { useAppInfo } from './queries';
import { StatusCard } from './status-card';

export function HomePage() {
  const { t } = useTranslation();
  const info = useAppInfo();

  return (
    <div className="mx-auto max-w-[1200px]">
      <nav aria-label="breadcrumb" className="text-small text-text-3">
        {t('home.breadcrumb')}
      </nav>
      <h1 className="mt-2 text-h1 font-semibold tracking-tight md:text-display">{t('home.title')}</h1>
      <p className="mt-2 text-body text-text-2" data-testid="home-subtitle">
        {t('home.subtitle', { version: info.data?.coreVersion ?? '…' })}
      </p>
      <div className="mt-8 grid grid-cols-1 gap-6 lg:grid-cols-12">
        <div className="lg:col-span-7">
          <AllocationCard />
        </div>
        <div className="flex flex-col gap-6 lg:col-span-5">
          <StatusCard />
          <NextStepCard />
        </div>
      </div>
    </div>
  );
}
