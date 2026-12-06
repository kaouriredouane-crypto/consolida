import type { ReactNode } from 'react';
import { PageHeader } from '@/components/ui/page-header';
import { Skeleton } from '@/components/ui/skeleton';
import { ExportMenu } from '@/features/export/export-menu';
import { ShareMenu } from '@/features/share/share-menu';
import { useCodeT } from '@/lib/i18n-helpers';
import { useFilters } from '@/stores/filters';
import { DashboardGate, type DashboardContext } from './dashboard-gate';
import { useFilterTexts } from './filter-fields';

interface Props {
  /** Navigation group and item of the breadcrumb. */
  group: 'steering' | 'data';
  nav: string;
  title: string;
  /** What is measured (first part of the subtitle, DESIGN §6.2). */
  measure: string;
  testId: string;
  /** Hides the unit (pages without amounts). */
  noUnit?: boolean;
  children: (ctx: DashboardContext) => ReactNode;
}

function PageSkeleton({ testId }: { testId: string }) {
  return (
    <div className="mx-auto max-w-[1280px]" data-testid={`${testId}-loading`}>
      <Skeleton className="h-9 w-96 max-w-full" />
      <Skeleton className="mt-3 h-4 w-[32rem] max-w-full" />
      <Skeleton className="mt-8 h-16 w-full" />
      <Skeleton className="mt-6 h-80 w-full" />
    </div>
  );
}

/** Frame of an analysis page: common filters, header, empty states. */
export function DashboardPage({ group, nav, title, measure, testId, noUnit, children }: Props) {
  const { tc } = useCodeT();
  const breadcrumb = [tc(`nav.groups.${group}`), tc(`nav.${nav}`)];
  return (
    <DashboardGate
      skeleton={<PageSkeleton testId={testId} />}
      header={<PageHeader breadcrumb={breadcrumb} title={title} subtitle={measure} />}
    >
      {(ctx) => (
        <Framed
          ctx={ctx}
          breadcrumb={breadcrumb}
          title={title}
          measure={measure}
          testId={testId}
          noUnit={noUnit}
        >
          {children(ctx)}
        </Framed>
      )}
    </DashboardGate>
  );
}

function Framed({
  ctx,
  breadcrumb,
  title,
  measure,
  testId,
  noUnit,
  children,
}: {
  ctx: DashboardContext;
  breadcrumb: string[];
  title: string;
  measure: string;
  testId: string;
  noUnit?: boolean | undefined;
  children: ReactNode;
}) {
  const { t } = useCodeT();
  const { unit, mode } = useFilters();
  const texts = useFilterTexts(ctx.view, ctx.structure, ctx.resolved);
  const modeLabel = mode === 'consolidated' ? t('filters.consolidated') : t('filters.aggregated');
  const subtitle = noUnit
    ? [measure, texts.months, texts.perimeter].join(', ')
    : t('common.scopeLine', {
        measure,
        unit: t(`units.${unit}`),
        period: texts.months,
        scope: texts.perimeter,
        mode: modeLabel.toLowerCase(),
      });
  return (
    <div className="mx-auto flex max-w-[1280px] flex-col gap-6" data-testid={testId}>
      <PageHeader
        breadcrumb={breadcrumb}
        title={title}
        subtitle={subtitle}
        actions={
          <>
            <ShareMenu />
            <ExportMenu />
          </>
        }
      />
      {children}
    </div>
  );
}
