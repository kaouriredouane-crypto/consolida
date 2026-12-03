import { useMutation, useQueryClient } from '@tanstack/react-query';
import { Download } from 'lucide-react';
import { useState } from 'react';
import type { ImportReport } from '@/backend/generated/ImportReport';
import { Button } from '@/components/ui/button';
import { Select } from '@/components/ui/field';
import { useToasts } from '@/components/ui/toast';
import { errorMessage } from '@/lib/errors';
import { useCodeT } from '@/lib/i18n-helpers';
import type { Option } from './record-fields';
import { SETTINGS_KEY } from './use-settings';

/**
 * Adds a ready-made template (chart of accounts, driver units). Existing
 * codes are never overwritten: the toast says how many were added.
 */
export function TemplatePicker({
  id,
  label,
  options,
  apply,
}: {
  id: string;
  label: string;
  options: Option[];
  apply: (value: string) => Promise<ImportReport>;
}) {
  const { t } = useCodeT();
  const client = useQueryClient();
  const push = useToasts((s) => s.push);
  const [value, setValue] = useState(options[0]?.value ?? '');
  const run = useMutation({
    mutationFn: () => apply(value),
    onSuccess: (r) => {
      void client.invalidateQueries({ queryKey: SETTINGS_KEY });
      push({ text: t('settings.templateDone', { imported: r.imported, skipped: r.skipped }) });
    },
  });
  return (
    <div className="flex flex-wrap items-center gap-2">
      <Select
        aria-label={label}
        value={value}
        onChange={(e) => setValue(e.target.value)}
        className="w-auto max-w-56"
        data-testid={`${id}-template`}
      >
        {options.map((o) => (
          <option key={o.value} value={o.value}>
            {o.label}
          </option>
        ))}
      </Select>
      <Button
        variant="secondary"
        disabled={run.isPending}
        onClick={() => run.mutate()}
        data-testid={`${id}-template-apply`}
      >
        <Download aria-hidden="true" />
        {label}
      </Button>
      {run.error ? (
        <p role="alert" className="w-full text-caption text-negative">
          {errorMessage(t, run.error)}
        </p>
      ) : null}
    </div>
  );
}
