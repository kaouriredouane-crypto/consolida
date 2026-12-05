import { useQuery } from '@tanstack/react-query';
import { Link } from '@tanstack/react-router';
import { Download, ExternalLink, Search } from 'lucide-react';
import { useState } from 'react';
import type { KpiSearch } from '@/backend/generated/KpiSearch';
import { getBackend } from '@/backend';
import { Button } from '@/components/ui/button';
import { Field, Select } from '@/components/ui/field';
import { SidePanel } from '@/components/ui/side-panel';
import { useToasts } from '@/components/ui/toast';
import { errorMessage } from '@/lib/errors';
import { useCodeT } from '@/lib/i18n-helpers';
import { rpc } from '@/project/use-project';
import { useKpiFileDownload } from './kpi-file';

interface Props {
  /** `ALL` and the sectors of the perimeter. */
  sectors: string[];
  canEdit: boolean;
}

/**
 * Search for best practices (PRD EX-K04): after the consent text, opens the
 * system browser on prepared searches; nothing from Consolida is sent. The
 * user comes back with a KPI file (blank model downloadable here).
 */
export function KpiResearch({ sectors, canEdit }: Props) {
  const { t, tc } = useCodeT();
  const push = useToasts((s) => s.push);
  const [open, setOpen] = useState(false);
  const [sector, setSector] = useState(sectors[1] ?? sectors[0] ?? 'ALL');
  const download = useKpiFileDownload();
  const searches = useQuery({
    queryKey: ['kpi-searches', sector],
    queryFn: () => rpc<KpiSearch[]>({ cmd: 'kpiSearches', args: { sector } }),
    enabled: open,
  });
  const label = (s: string) => (s === 'ALL' ? t('sectorKpis.sections.ALL') : tc(`sectorsList.${s}`));
  const launch = async (index: number) => {
    try {
      await (await getBackend()).openKpiSearch(sector, index);
    } catch (e) {
      push({ text: errorMessage(t, e) });
    }
  };
  return (
    <>
      <Button variant="secondary" onClick={() => setOpen(true)} data-testid="kpi-research">
        <Search aria-hidden="true" />
        {t('kpiSearch.button')}
      </Button>
      <SidePanel open={open} onOpenChange={setOpen} title={t('kpiSearch.title')}>
        <div className="flex flex-col gap-6" data-testid="kpi-research-panel">
          <p
            className="rounded-sm border border-border bg-surface-2 px-4 py-3 text-body text-text"
            data-testid="kpi-research-consent"
          >
            {t('kpiSearch.consent')}
          </p>
          <Field label={t('settings.fields.sector')}>
            {(p) => (
              <Select
                id={p.id}
                value={sector}
                onChange={(e) => setSector(e.target.value)}
                data-testid="kpi-research-sector"
              >
                {sectors.map((s) => (
                  <option key={s} value={s}>
                    {label(s)}
                  </option>
                ))}
              </Select>
            )}
          </Field>
          <ul className="flex flex-col gap-2" data-testid="kpi-research-list">
            {(searches.data ?? []).map((s, i) => (
              <li
                key={s.url}
                className="flex items-center justify-between gap-3 rounded-sm border border-border px-3 py-2"
              >
                <div className="min-w-0">
                  <p className="caption-label text-text-3">
                    {t(`kpiSearch.lang.${s.lang === 'en' ? 'en' : 'fr'}`)}
                  </p>
                  <p className="truncate text-body text-text" title={s.query}>
                    {s.query}
                  </p>
                </div>
                <Button
                  variant="secondary"
                  size="sm"
                  onClick={() => void launch(i)}
                  data-testid="kpi-research-open"
                  aria-label={`${t('kpiSearch.open')} : ${s.query}`}
                >
                  <ExternalLink aria-hidden="true" />
                  {t('kpiSearch.open')}
                </Button>
              </li>
            ))}
          </ul>
          <section className="flex flex-col gap-2">
            <h3 className="caption-label text-text-2">{t('kpiSearch.backTitle')}</h3>
            <p className="text-small text-text-2">{t('kpiSearch.backBody')}</p>
            <div className="flex flex-wrap items-center gap-3">
              <Button
                variant="secondary"
                onClick={download.template}
                disabled={download.busy !== null}
                data-testid="kpi-template"
              >
                <Download aria-hidden="true" />
                {t('kpiFile.template')}
              </Button>
              {canEdit ? (
                <Link to="/settings/kpi" className="text-small font-medium text-accent hover:underline">
                  {t('kpiSearch.importLink')}
                </Link>
              ) : null}
            </div>
          </section>
        </div>
      </SidePanel>
    </>
  );
}
