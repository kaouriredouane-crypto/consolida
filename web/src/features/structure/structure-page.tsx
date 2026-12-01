import { Building, Building2, ChevronDown, Layers, Plus } from 'lucide-react';
import { useState } from 'react';
import type { Structure } from '@/backend/generated/Structure';
import { DemoGate } from '@/components/demo-gate';
import { Button } from '@/components/ui/button';
import { Card, CardBody, CardHeader } from '@/components/ui/card';
import { PageHeader } from '@/components/ui/page-header';
import { Skeleton } from '@/components/ui/skeleton';
import { StatusChip, type Tone } from '@/components/ui/status-chip';
import { cn } from '@/lib/cn';
import { formatBps, formatCompact } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { AxesMatrix } from './axes-matrix';

const typeTone: Record<string, Tone> = { CHARGES: 'warning', PRODUITS: 'accent', MIXTE: 'positive' };

function StructureContent({ structure }: { structure: Structure }) {
  const { t, tc } = useCodeT();
  const [selected, setSelected] = useState('UA');
  const entity = structure.entities.find((e) => e.code === selected) ?? structure.entities[0];
  if (!entity) return null;
  const fields: [string, string][] = [
    [t('structure.fields.code'), entity.code],
    [t('structure.fields.sector'), tc(`structure.sectors.${entity.sector}`)],
    [t('structure.fields.currency'), entity.currency],
    [t('structure.fields.fyStart'), tc(`structure.months.${entity.fyStartMonth}`)],
    [t('structure.fields.ownership'), formatBps(entity.ownershipBps)],
    [t('structure.fields.city'), entity.city],
    [t('structure.fields.budgetRevenue'), formatCompact(entity.budgetRevenue)],
    [t('structure.fields.budgetCharges'), formatCompact(entity.budgetCharges)],
  ];

  return (
    <div className="mx-auto flex max-w-[1280px] flex-col gap-6">
      <PageHeader
        breadcrumb={[t('nav.groups.settings'), t('nav.structure')]}
        title={t('structure.title')}
        subtitle={t('structure.subtitle')}
        actions={
          <Button>
            <Plus aria-hidden="true" />
            {t('structure.addEntity')}
          </Button>
        }
      />
      <div className="grid grid-cols-1 gap-6 lg:grid-cols-[300px_minmax(0,1fr)]">
        <Card aria-labelledby="tree">
          <CardHeader titleId="tree" title={t('structure.tree')} />
          <CardBody className="px-3">
            <div role="tree" aria-labelledby="tree" className="text-body" data-testid="structure-tree">
              <div
                role="treeitem"
                aria-expanded="true"
                aria-selected="false"
                className="flex items-center gap-2 rounded-sm px-2 py-1.5 font-semibold"
              >
                <ChevronDown className="size-3.5 text-text-3" aria-hidden="true" />
                <Layers className="size-4 text-accent" aria-hidden="true" />
                {structure.holdingName}
              </div>
              <div role="group" className="ms-4 border-s border-border ps-2">
                {structure.entities.map((e) => (
                  <div key={e.code}>
                    <button
                      type="button"
                      role="treeitem"
                      aria-selected={e.code === selected}
                      aria-expanded="true"
                      onClick={() => setSelected(e.code)}
                      className={cn(
                        'flex w-full items-center gap-2 rounded-sm px-2 py-1.5 text-start',
                        e.code === selected ? 'bg-accent-soft font-medium text-accent' : 'hover:bg-surface-2',
                      )}
                    >
                      <Building2 className="size-4 shrink-0" aria-hidden="true" />
                      <span className="truncate">{e.shortName}</span>
                      <span className="ms-auto text-caption text-text-3">{e.code}</span>
                    </button>
                    <ul role="group" className="ms-5 border-s border-border ps-2">
                      {e.bus.map((b) => (
                        <li
                          key={b.code}
                          role="treeitem"
                          aria-selected="false"
                          className="flex items-center gap-2 px-2 py-1 text-small text-text-2"
                        >
                          <Building className="size-3.5 shrink-0 text-text-3" aria-hidden="true" />
                          <span className="truncate">{b.name}</span>
                          {b.budgetType !== 'MIXTE' ? (
                            <span
                              title={tc(`structure.budgetTypes.${b.budgetType}`)}
                              className={cn(
                                'ms-auto size-2 shrink-0 rounded-full',
                                b.budgetType === 'CHARGES' ? 'bg-warning' : 'bg-accent',
                              )}
                            />
                          ) : null}
                        </li>
                      ))}
                    </ul>
                  </div>
                ))}
              </div>
            </div>
          </CardBody>
        </Card>
        <div className="flex min-w-0 flex-col gap-6">
          <Card aria-labelledby="entity-card" data-testid="entity-card">
            <CardHeader
              titleId="entity-card"
              title={entity.name}
              subtitle={t('structure.entityCard')}
              action={<StatusChip tone="positive">{tc(`structure.sectors.${entity.sector}`)}</StatusChip>}
            />
            <CardBody>
              <dl className="grid grid-cols-2 gap-x-6 gap-y-4 md:grid-cols-4">
                {fields.map(([k, v]) => (
                  <div key={k} className="min-w-0">
                    <dt className="caption-label text-text-3">{k}</dt>
                    <dd className="mt-1 truncate text-body font-medium tabular">{v}</dd>
                  </div>
                ))}
              </dl>
              <h3 className="mt-6 text-h3 font-semibold">{t('structure.fields.bus')}</h3>
              <div className="mt-2 overflow-x-auto">
                <table className="w-full min-w-[560px] text-body">
                  <thead>
                    <tr className="border-b border-border text-text-3">
                      <th scope="col" className="caption-label py-2 text-start">
                        {t('common.bu')}
                      </th>
                      <th scope="col" className="caption-label py-2 text-start">
                        {t('structure.fields.type')}
                      </th>
                      <th scope="col" className="caption-label py-2 text-start">
                        {t('structure.fields.role')}
                      </th>
                      <th scope="col" className="caption-label py-2 text-start">
                        {t('structure.fields.owner')}
                      </th>
                      <th scope="col" className="caption-label py-2 text-end">
                        {t('structure.fields.budgetRevenue')}
                      </th>
                    </tr>
                  </thead>
                  <tbody>
                    {entity.bus.map((b) => (
                      <tr key={b.code} className="h-[var(--row-height)] border-b border-border last:border-0">
                        <th scope="row" className="text-start font-medium">
                          {b.name} <span className="text-caption font-normal text-text-3">{b.code}</span>
                        </th>
                        <td>
                          <StatusChip tone={typeTone[b.budgetType] ?? 'neutral'}>
                            {tc(`structure.budgetTypes.${b.budgetType}`)}
                          </StatusChip>
                        </td>
                        <td className="text-text-2">{tc(`structure.roles.${b.role}`)}</td>
                        <td className="text-text-2">{b.owner}</td>
                        <td className="text-end tabular">
                          {b.budgetRevenue === 0 ? '—' : formatCompact(b.budgetRevenue)}
                        </td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            </CardBody>
          </Card>
          <AxesMatrix structure={structure} />
        </div>
      </div>
    </div>
  );
}

/** Structure settings (DESIGN §7, screen 5). */
export function StructurePage() {
  return (
    <DemoGate skeleton={<Skeleton className="mx-auto h-[640px] max-w-[1280px] rounded-md" />}>
      {(data) => <StructureContent structure={data.structure} />}
    </DemoGate>
  );
}
