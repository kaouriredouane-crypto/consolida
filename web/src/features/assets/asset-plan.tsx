import type { Asset } from '@/backend/generated/Asset';
import { ErrorState } from '@/components/ui/error-state';
import { SidePanel } from '@/components/ui/side-panel';
import { Skeleton } from '@/components/ui/skeleton';
import { errorMessage } from '@/lib/errors';
import { formatBps, formatMoney } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { shortDate } from './format';
import { useAssetPlan } from './use-assets';

const CELL = 'px-2 py-1.5 text-end tabular whitespace-nowrap';

/** Depreciation plan of one asset, fiscal year by fiscal year. */
export function AssetPlan({ asset, onClose }: { asset: Asset | null; onClose: () => void }) {
  const { t, tc, locale } = useCodeT();
  const plan = useAssetPlan(asset ? { entity: asset.entity, code: asset.code } : null);
  const data = plan.data;
  const facts = data
    ? [
        { key: 'method', value: t(`assets.methods.${data.asset.method}`) },
        { key: 'cost', value: formatMoney(data.asset.cost) },
        { key: 'inService', value: shortDate(data.asset.inService) },
        { key: 'rate', value: data.rateBps !== null ? formatBps(data.rateBps) : '—' },
        {
          key: 'coefficient',
          value: data.coefficient !== null ? (data.coefficient / 100).toLocaleString(locale) : '—',
        },
        { key: 'depreciationAccount', value: data.depreciationAccount ?? '—' },
        { key: 'dotationAccount', value: data.dotationAccount ?? '—' },
      ]
    : [];
  return (
    <SidePanel
      open={asset !== null}
      onOpenChange={(o) => !o && onClose()}
      title={asset ? `${asset.code} · ${asset.label}` : ''}
      description={t('assets.plan.description')}
    >
      {plan.isError ? (
        <ErrorState onRetry={() => void plan.refetch()} message={errorMessage(t, plan.error)} />
      ) : !data ? (
        <div className="flex flex-col gap-3">
          <Skeleton className="h-24 w-full" />
          <Skeleton className="h-64 w-full" />
        </div>
      ) : (
        <div className="flex flex-col gap-5" data-testid="as-plan">
          <dl className="grid grid-cols-2 gap-x-4 gap-y-3 text-small">
            {facts.map((f) => (
              <div key={f.key} className="min-w-0">
                <dt className="text-caption text-text-3">{tc(`assets.plan.${f.key}`)}</dt>
                <dd className="font-medium tabular" data-testid={`as-plan-${f.key}`}>
                  {f.value}
                </dd>
              </div>
            ))}
          </dl>
          {data.years.length === 0 ? (
            <p className="text-small text-text-2">{t('assets.plan.none')}</p>
          ) : (
            <div className="overflow-x-auto rounded-md border border-border">
              <table className="w-full text-small" data-testid="as-plan-years">
                <caption className="sr-only">{t('assets.plan.title')}</caption>
                <thead className="text-caption text-text-3">
                  <tr>
                    <th scope="col" className="px-2 py-1.5 text-start font-medium">
                      {t('assets.plan.year')}
                    </th>
                    <th scope="col" className="px-2 py-1.5 text-end font-medium">
                      {t('assets.plan.opening')}
                    </th>
                    <th scope="col" className="px-2 py-1.5 text-end font-medium">
                      {t('assets.plan.dotation')}
                    </th>
                    <th scope="col" className="px-2 py-1.5 text-end font-medium">
                      {t('assets.plan.cumulated')}
                    </th>
                    <th scope="col" className="px-2 py-1.5 text-end font-medium">
                      {t('assets.plan.closing')}
                    </th>
                  </tr>
                </thead>
                <tbody>
                  {data.years.map((y) => (
                    <tr key={y.fiscalYear} className="border-t border-border">
                      <th scope="row" className="px-2 py-1.5 text-start font-medium whitespace-nowrap">
                        {y.fiscalYear}
                        <span className="block text-caption font-normal text-text-3">
                          {shortDate(y.start)} – {shortDate(y.end)}
                        </span>
                      </th>
                      <td className={CELL}>{formatMoney(y.opening)}</td>
                      <td className={`${CELL} font-medium`}>{formatMoney(y.dotation)}</td>
                      <td className={CELL}>{formatMoney(y.cumulated)}</td>
                      <td className={CELL}>{formatMoney(y.closing)}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          )}
          <p className="text-caption text-text-3">{t(`assets.plan.rule.${data.asset.method}`)}</p>
        </div>
      )}
    </SidePanel>
  );
}
