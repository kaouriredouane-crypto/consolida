import { useCallback, useEffect, useMemo } from 'react';
import type { Headline } from '@/backend/generated/Headline';
import type { DashboardContext } from '@/features/dashboard/dashboard-gate';
import { useFilterTexts } from '@/features/dashboard/filter-fields';
import { useHeadlineText } from '@/features/dashboard/headline';
import { useTitles } from '@/features/dashboard/use-dashboard';
import type { Labels } from '@/features/consolidation/use-consolidation';
import { formatPeriod } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { useFilters } from '@/stores/filters';
import { notesSheet } from './pages/notes';
import { useReportStore } from './report-store';

/** Texts and labels shared by the builders of the exported pages. */
export interface Kit {
  tr: (key: string, values?: Record<string, string>) => string;
  labels: Labels;
  /** Title shown on the screen: edited by a controller, or generated. */
  headline: (h: Headline, titleKey?: string) => string;
  /** Subtitle (DESIGN §6.2); amounts are exported in currency units. */
  scope: (measure: string, money?: boolean) => string;
  /** Label of an activity driver (number of students…). */
  driver: (code: string | null) => string;
  /** Month `AAAA-MM` in words. */
  period: (p: string) => string;
}

export function useExportKit(ctx: DashboardContext): Kit {
  const { t, tc, i18n, locale } = useCodeT();
  const en = i18n.language === 'en';
  const drivers = ctx.view.settings.drivers;
  const driver = useCallback(
    (code: string | null) => {
      const d = drivers.find((x) => x.code === code);
      return d ? (en ? d.labelEn : d.labelFr) : (code ?? '');
    },
    [drivers, en],
  );
  const { mode } = useFilters();
  const titles = useTitles().data;
  const generated = useHeadlineText(ctx.labels);
  const texts = useFilterTexts(ctx.view, ctx.structure, ctx.resolved);
  const headline = useCallback(
    (h: Headline, key?: string) => titles?.find((x) => x.key === key)?.text ?? generated(h),
    [titles, generated],
  );
  const scope = useCallback(
    (measure: string, money = true) => {
      const modeLabel = (
        mode === 'consolidated' ? t('filters.consolidated') : t('filters.aggregated')
      ).toLowerCase();
      return money
        ? t('common.scopeLine', {
            measure,
            unit: t('units.MAD'),
            period: texts.months,
            scope: texts.perimeter,
            mode: modeLabel,
          })
        : [measure, texts.months, texts.perimeter].join(', ');
    },
    [t, mode, texts.months, texts.perimeter],
  );
  const period = useCallback((p: string) => formatPeriod(p, locale, 'short'), [locale]);
  const kit = useMemo(
    () => ({ tr: tc, labels: ctx.labels, headline, scope, driver, period }),
    [tc, ctx.labels, headline, scope, driver, period],
  );
  // Cover and comments of the PDF report, from the filters of the page.
  const setReport = useReportStore((s) => s.set);
  const { request } = ctx;
  useEffect(() => {
    const notesScope = {
      version: request.compare,
      from: request.from,
      to: request.to,
      perimeter: request.perimeter,
    };
    setReport({
      cover: {
        scope: texts.perimeter,
        period: texts.months,
        versions: `${ctx.labels.version(request.reference)} → ${ctx.labels.version(request.compare)}`,
      },
      scope: notesScope,
      notes: (comments, exportCtx) =>
        notesSheet(comments, notesScope, kit, exportCtx, t('export.pdf.notesSource')),
    });
    return () => setReport(null);
  }, [setReport, request, texts.perimeter, texts.months, ctx.labels, kit, t]);
  return kit;
}
