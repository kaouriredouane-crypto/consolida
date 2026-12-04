import type { EntityNode } from '@/backend/generated/EntityNode';
import type { GatewayTarget } from '@/backend/generated/GatewayTarget';
import type { PermanentsBasis } from '@/backend/generated/PermanentsBasis';
import type { Version } from '@/backend/generated/Version';
import { Field, Select } from '@/components/ui/field';
import { SegmentedControl } from '@/components/ui/segmented-control';
import { useCodeT } from '@/lib/i18n-helpers';

interface Props {
  target: GatewayTarget;
  versions: Version[];
  entities: EntityNode[];
  /** Nominative method: the user chooses the basis of the permanents. */
  basis: boolean;
  onChange: (target: GatewayTarget) => void;
}

/** Version, entity and BU that receive the publication. */
export function TargetPicker({ target, versions, entities, basis, onChange }: Props) {
  const { t, tc } = useCodeT();
  const bus = entities.find((e) => e.entity.code === target.entity)?.bus ?? [];
  return (
    <div className="grid grid-cols-1 gap-4 sm:grid-cols-2" data-testid="gateway-target">
      <div className="sm:col-span-2">
        <Field label={t('pedagogy.bridge.version')}>
          {({ id }) => (
            <Select
              id={id}
              value={target.version}
              data-testid="gateway-version"
              onChange={(e) => onChange({ ...target, version: e.target.value })}
            >
              {versions.map((v) => (
                <option key={v.code} value={v.code} disabled={v.locked}>
                  {v.code} · {v.label}
                  {v.locked ? ` (${t('pedagogy.bridge.locked')})` : ''}
                </option>
              ))}
            </Select>
          )}
        </Field>
      </div>
      <Field label={t('pedagogy.bridge.entity')}>
        {({ id }) => (
          <Select
            id={id}
            value={target.entity}
            data-testid="gateway-entity"
            onChange={(e) => {
              const first = entities.find((n) => n.entity.code === e.target.value)?.bus[0];
              onChange({ ...target, entity: e.target.value, bu: first?.code ?? '' });
            }}
          >
            {entities.map((n) => (
              <option key={n.entity.code} value={n.entity.code}>
                {n.entity.code} · {n.entity.name}
              </option>
            ))}
          </Select>
        )}
      </Field>
      <Field label={t('pedagogy.bridge.bu')}>
        {({ id }) => (
          <Select
            id={id}
            value={target.bu}
            data-testid="gateway-bu"
            onChange={(e) => onChange({ ...target, bu: e.target.value })}
          >
            {bus.map((b) => (
              <option key={b.code} value={b.code}>
                {b.code} · {b.name}
              </option>
            ))}
          </Select>
        )}
      </Field>
      {basis ? (
        <div className="flex flex-col gap-1.5 sm:col-span-2">
          <span className="text-small font-medium text-text">{t('pedagogy.bridge.basis')}</span>
          <SegmentedControl<PermanentsBasis>
            label={t('pedagogy.bridge.basis')}
            value={target.basis}
            options={(['CASH', 'VALUED'] as const).map((b) => ({
              value: b,
              label: tc(`pedagogy.bridge.bases.${b}`),
            }))}
            onChange={(b) => onChange({ ...target, basis: b })}
            testId="gateway-basis"
          />
          <p className="text-caption text-text-3">{tc(`pedagogy.bridge.basisHelp.${target.basis}`)}</p>
        </div>
      ) : null}
    </div>
  );
}
