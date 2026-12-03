import { useState } from 'react';
import { ClipboardPaste } from 'lucide-react';
import type { CurrencyRate } from '@/backend/generated/CurrencyRate';
import type { ImportReport } from '@/backend/generated/ImportReport';
import { Button } from '@/components/ui/button';
import { Card, CardBody, CardHeader } from '@/components/ui/card';
import { StatusChip } from '@/components/ui/status-chip';
import { errorMessage } from '@/lib/errors';
import { formatDecimalString } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { rpc } from '@/project/use-project';
import type { FieldSpec } from './record-fields';
import { RecordSection } from './record-section';
import { useOptions, type SettingsData } from './settings-data';
import { useSettingsMutation } from './use-settings';

const rateKey = (r: CurrencyRate) => `${r.from}:${r.to}:${r.period}:${r.rateType}`;

/** Pasted table of rates, checked line by line by the core. */
function ImportCard({ canEdit }: { canEdit: boolean }) {
  const { t, tc } = useCodeT();
  const [text, setText] = useState('');
  const run = useSettingsMutation(
    (value: string) => rpc<ImportReport>({ cmd: 'importRates', args: { text: value } }),
    'settings.rates.imported',
  );
  const report = run.data;
  if (!canEdit) return null;
  return (
    <Card aria-labelledby="rates-import">
      <CardHeader
        titleId="rates-import"
        title={t('settings.rates.import')}
        subtitle={t('settings.rates.importHint')}
      />
      <CardBody className="flex flex-col gap-4">
        <label className="sr-only" htmlFor="rates-import-text">
          {t('settings.rates.import')}
        </label>
        <textarea
          id="rates-import-text"
          rows={5}
          value={text}
          onChange={(e) => setText(e.target.value)}
          placeholder={'EUR;MAD;2027-01;AVG;10,85\nUSD;MAD;2027-01;CLOSE;9,92'}
          className="w-full rounded-sm border border-border bg-surface px-3 py-2 font-mono text-small"
          data-testid="rates-import-text"
        />
        <div className="flex flex-wrap items-center gap-3">
          <Button
            variant="secondary"
            disabled={!text.trim() || run.isPending}
            onClick={() => run.mutate(text)}
            data-testid="rates-import-run"
          >
            <ClipboardPaste aria-hidden="true" />
            {t('settings.rates.importRun')}
          </Button>
          {report ? (
            <>
              <StatusChip tone="positive">
                {t('settings.rates.importedCount', { count: report.imported })}
              </StatusChip>
              {report.errors.length ? (
                <StatusChip tone="warning">
                  {t('settings.rates.errorCount', { count: report.errors.length })}
                </StatusChip>
              ) : null}
            </>
          ) : null}
        </div>
        {run.error ? (
          <p role="alert" className="text-small text-negative">
            {errorMessage(t, run.error)}
          </p>
        ) : null}
        {report?.errors.length ? (
          <ul className="flex flex-col gap-1 text-small" data-testid="rates-import-errors">
            {report.errors.map((e) => (
              <li key={e.line} className="text-text-2">
                <span className="font-medium text-negative">
                  {t('settings.rates.line', { line: e.line })}
                </span>{' '}
                {tc(e.messageKey)}
              </li>
            ))}
          </ul>
        ) : null}
      </CardBody>
    </Card>
  );
}

/** Exchange rates by period and type (EX-P20). */
export function RatesSection(data: SettingsData) {
  const { t, tc } = useCodeT();
  const { codes } = useOptions(data);
  const fields: FieldSpec<CurrencyRate>[] = [
    { name: 'from', label: t('settings.fields.from'), type: 'text', maxLength: 3, upper: true, locked: true },
    { name: 'to', label: t('settings.fields.to'), type: 'text', maxLength: 3, upper: true, locked: true },
    {
      name: 'period',
      label: t('settings.fields.period'),
      type: 'text',
      maxLength: 7,
      locked: true,
      help: t('settings.rates.periodHelp'),
    },
    {
      name: 'rateType',
      label: t('settings.fields.rateType'),
      type: 'select',
      options: codes('settings.rateTypes', ['AVG', 'CLOSE', 'BUDGET']),
      locked: true,
    },
    {
      name: 'rate',
      label: t('settings.fields.rate'),
      type: 'text',
      maxLength: 20,
      mono: true,
      wide: true,
      help: t('settings.rates.rateHelp'),
    },
  ];
  const rows = [...data.view.settings.rates].sort(
    (a, b) => b.period.localeCompare(a.period) || rateKey(a).localeCompare(rateKey(b)),
  );
  return (
    <div className="flex flex-col gap-6">
      <RecordSection<CurrencyRate>
        id="rates"
        kind="RATE"
        rows={rows}
        keyOf={rateKey}
        canEdit={data.canEdit}
        fields={fields}
        blank={() => ({ from: 'EUR', to: data.view.holding.currency, period: '', rateType: 'AVG', rate: '' })}
        columns={[
          {
            key: 'pair',
            header: t('settings.rates.pair'),
            cell: (r) => `${r.from} → ${r.to}`,
            className: 'font-mono',
          },
          { key: 'period', header: t('settings.fields.period'), cell: (r) => r.period, className: 'tabular' },
          {
            key: 'type',
            header: t('settings.fields.rateType'),
            cell: (r) => tc(`settings.rateTypes.${r.rateType}`),
            className: 'text-text-2',
          },
          {
            key: 'rate',
            header: t('settings.fields.rate'),
            cell: (r) => formatDecimalString(r.rate),
            align: 'end',
          },
        ]}
      />
      <ImportCard canEdit={data.canEdit} />
    </div>
  );
}
