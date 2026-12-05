import { useState } from 'react';
import type { KpiFile } from '@/backend/generated/KpiFile';
import { getBackend } from '@/backend';
import { useToasts } from '@/components/ui/toast';
import { errorMessage } from '@/lib/errors';
import { useCodeT } from '@/lib/i18n-helpers';
import { rpc } from '@/project/use-project';

/** Saves a KPI file (JSON, 2-space indented) under `name`. */
async function saveKpiFile(file: KpiFile, name: string): Promise<boolean> {
  const bytes = new TextEncoder().encode(`${JSON.stringify(file, null, 2)}\n`);
  return (await getBackend()).saveFile(name, bytes);
}

/** Download of the blank model or export of the project's custom KPIs (EX-K04). */
export function useKpiFileDownload() {
  const { t } = useCodeT();
  const push = useToasts((s) => s.push);
  const [busy, setBusy] = useState<'template' | 'export' | null>(null);
  const run = async (kind: 'template' | 'export') => {
    setBusy(kind);
    try {
      const file = await rpc<KpiFile>({ cmd: kind === 'template' ? 'kpiTemplate' : 'kpiExport' });
      const name =
        kind === 'template'
          ? 'consolida-kpi-modele.json'
          : `consolida-kpi-${new Date().toISOString().slice(0, 10)}.json`;
      if (await saveKpiFile(file, name)) push({ text: t('export.saved', { file: name }) });
    } catch (e) {
      push({ text: errorMessage(t, e) });
    } finally {
      setBusy(null);
    }
  };
  return { busy, template: () => void run('template'), exportKpis: () => void run('export') };
}
