import { Download, Loader2 } from 'lucide-react';
import { useState } from 'react';
import { getBackend } from '@/backend';
import { Button } from '@/components/ui/button';
import { useToasts } from '@/components/ui/toast';
import { useCodeT } from '@/lib/i18n-helpers';
import { useStructure } from '@/project/use-project';
import { useSettings } from '../../settings/use-settings';
import type { ImportKind } from '../wizard/store';
import { buildTemplate } from './templates';
import { writeTemplate } from './write-template';

/** Downloads the standard Excel template of a kind of import (EX-I13). */
export function TemplateButton({ kind }: { kind: ImportKind }) {
  const { t, tc, i18n } = useCodeT();
  const settings = useSettings().data;
  const structure = useStructure().data;
  const push = useToasts((s) => s.push);
  const [busy, setBusy] = useState(false);
  const [failed, setFailed] = useState(false);
  const download = async () => {
    setBusy(true);
    setFailed(false);
    try {
      const template = buildTemplate(kind, tc, {
        structure,
        settings: settings?.settings,
        currency: settings?.holding.currency ?? 'MAD',
        lang: i18n.language === 'en' ? 'en' : 'fr',
      });
      const bytes = await writeTemplate(template);
      const saved = await (await getBackend()).saveFile(template.fileName, bytes);
      if (saved) push({ text: t('import.templates.saved', { file: template.fileName }) });
    } catch {
      setFailed(true);
    } finally {
      setBusy(false);
    }
  };
  return (
    <div className="flex flex-col items-start gap-1">
      <Button
        variant="secondary"
        onClick={() => void download()}
        disabled={busy}
        data-testid="import-template"
      >
        {busy ? <Loader2 className="animate-spin" aria-hidden="true" /> : <Download aria-hidden="true" />}
        {t('import.templates.download')}
      </Button>
      {failed ? (
        <p role="alert" className="text-caption text-negative">
          {t('import.templates.failed')}
        </p>
      ) : null}
    </div>
  );
}
