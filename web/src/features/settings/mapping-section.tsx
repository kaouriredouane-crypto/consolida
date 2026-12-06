import { useMutation } from '@tanstack/react-query';
import { ScanSearch } from 'lucide-react';
import { useState } from 'react';
import type { MappingPreview } from '@/backend/generated/MappingPreview';
import type { MappingRule } from '@/backend/generated/MappingRule';
import { Button } from '@/components/ui/button';
import { Card, CardBody, CardHeader } from '@/components/ui/card';
import { Field, Select } from '@/components/ui/field';
import { StatusChip } from '@/components/ui/status-chip';
import { errorMessage } from '@/lib/errors';
import { useCodeT } from '@/lib/i18n-helpers';
import { rpc } from '@/project/use-project';
import type { FieldSpec } from './record-fields';
import { RecordSection } from './record-section';
import { useOptions, type SettingsData } from './settings-data';

const MATCH_TYPES = ['EXACT', 'PREFIX', 'RANGE', 'REGEX'] as const;

/** Paste source lines and see which group account each one reaches. */
function PreviewCard({ entity }: { entity: string }) {
  const { t } = useCodeT();
  const [text, setText] = useState('');
  const preview = useMutation({
    mutationFn: () => rpc<MappingPreview>({ cmd: 'mappingPreview', args: { entity, text } }),
  });
  const result = preview.data;
  return (
    <Card aria-labelledby="mapping-preview">
      <CardHeader
        titleId="mapping-preview"
        title={t('settings.mapping.preview')}
        subtitle={t('settings.mapping.previewHint')}
      />
      <CardBody className="flex flex-col gap-4">
        <label className="sr-only" htmlFor="mapping-preview-text">
          {t('settings.mapping.preview')}
        </label>
        <textarea
          id="mapping-preview-text"
          rows={5}
          value={text}
          onChange={(e) => setText(e.target.value)}
          placeholder={'613400;Honoraires avocats\n617100;Salaires enseignants'}
          className="w-full rounded-sm border border-border bg-surface px-3 py-2 font-mono text-small"
          data-testid="mapping-preview-text"
        />
        <div className="flex flex-wrap items-center gap-3">
          <Button
            variant="secondary"
            onClick={() => preview.mutate()}
            disabled={!text.trim() || preview.isPending}
            data-testid="mapping-preview-run"
          >
            <ScanSearch aria-hidden="true" />
            {t('settings.mapping.previewRun')}
          </Button>
          {result ? (
            <>
              <StatusChip tone="positive">
                {t('settings.mapping.mapped', { count: result.mapped })}
              </StatusChip>
              <StatusChip tone={result.unmapped ? 'warning' : 'neutral'}>
                {t('settings.mapping.unmapped', { count: result.unmapped })}
              </StatusChip>
            </>
          ) : null}
        </div>
        {preview.error ? (
          <p role="alert" className="text-small text-negative">
            {errorMessage(t, preview.error)}
          </p>
        ) : null}
        {result && result.lines.length ? (
          <div tabIndex={0} className="scroll-region overflow-x-auto">
            <table className="w-full min-w-[520px] text-small" data-testid="mapping-preview-table">
              <thead>
                <tr className="border-b border-border text-text-3">
                  <th scope="col" className="caption-label py-2 text-start">
                    {t('settings.mapping.source')}
                  </th>
                  <th scope="col" className="caption-label py-2 text-start">
                    {t('settings.fields.label')}
                  </th>
                  <th scope="col" className="caption-label py-2 text-start">
                    {t('settings.fields.account')}
                  </th>
                  <th scope="col" className="caption-label py-2 text-start">
                    {t('settings.mapping.rule')}
                  </th>
                </tr>
              </thead>
              <tbody>
                {result.lines.map((l, i) => (
                  <tr key={`${l.code}-${i}`} className="h-9 border-b border-border last:border-0">
                    <th scope="row" className="text-start font-mono font-normal">
                      {l.code}
                    </th>
                    <td className="text-text-2">{l.label}</td>
                    <td>
                      {l.account ? (
                        <span className="font-mono font-medium">{l.account}</span>
                      ) : (
                        <StatusChip tone="warning">{t('settings.mapping.none')}</StatusChip>
                      )}
                    </td>
                    <td className="font-mono text-text-3">{l.rule ?? '—'}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        ) : null}
      </CardBody>
    </Card>
  );
}

/** Mapping rules of each entity to the group chart (EX-P12, EX-P13). */
export function MappingSection(data: SettingsData) {
  const { t, tc } = useCodeT();
  const { accounts, entities, codes } = useOptions(data);
  const [entity, setEntity] = useState(entities[0]?.value ?? '');
  const rows = data.view.settings.mappingRules.filter((r) => r.entity === entity);
  const fields: FieldSpec<MappingRule>[] = [
    { name: 'entity', label: t('common.entity'), type: 'select', options: entities, locked: true },
    {
      name: 'priority',
      label: t('settings.fields.priority'),
      type: 'int',
      min: 1,
      help: t('settings.mapping.priorityHelp'),
    },
    {
      name: 'matchType',
      label: t('settings.fields.matchType'),
      type: 'select',
      options: codes('settings.matchTypes', MATCH_TYPES),
    },
    {
      name: 'matchOn',
      label: t('settings.fields.matchOn'),
      type: 'select',
      options: codes('settings.matchOn', ['CODE', 'LABEL']),
    },
    {
      name: 'pattern',
      label: t('settings.fields.pattern'),
      type: 'text',
      mono: true,
      wide: true,
      help: t('settings.mapping.patternHelp'),
    },
    { name: 'account', label: t('settings.fields.account'), type: 'select', options: accounts, wide: true },
  ];
  return (
    <div className="flex flex-col gap-6">
      <div className="max-w-xs">
        <Field label={t('common.entity')}>
          {(p) => (
            <Select
              id={p.id}
              value={entity}
              onChange={(e) => setEntity(e.target.value)}
              data-testid="mapping-entity"
            >
              {entities.map((o) => (
                <option key={o.value} value={o.value}>
                  {o.label}
                </option>
              ))}
            </Select>
          )}
        </Field>
      </div>
      <RecordSection<MappingRule>
        id="mapping"
        kind="MAPPING_RULE"
        rows={rows}
        keyOf={(r) => r.id}
        canEdit={data.canEdit && Boolean(entity)}
        fields={fields}
        blank={() => ({
          id: '',
          entity,
          priority: (rows.at(-1)?.priority ?? 0) + 10,
          matchType: 'PREFIX',
          matchOn: 'CODE',
          pattern: '',
          account: accounts[0]?.value ?? '',
        })}
        columns={[
          {
            key: 'priority',
            header: t('settings.fields.priority'),
            cell: (r) => r.priority,
            className: 'tabular w-24',
          },
          {
            key: 'type',
            header: t('settings.fields.matchType'),
            cell: (r) =>
              `${tc(`settings.matchTypes.${r.matchType}`)} · ${tc(`settings.matchOn.${r.matchOn}`)}`,
            className: 'text-text-2',
          },
          {
            key: 'pattern',
            header: t('settings.fields.pattern'),
            cell: (r) => r.pattern,
            className: 'font-mono',
          },
          {
            key: 'account',
            header: t('settings.fields.account'),
            cell: (r) => accounts.find((a) => a.value === r.account)?.label ?? r.account,
          },
        ]}
      />
      {entity ? <PreviewCard entity={entity} /> : null}
    </div>
  );
}
