import { Building, Building2, ChevronDown, Layers, Pencil, Plus } from 'lucide-react';
import { useState } from 'react';
import type { EntityNode } from '@/backend/generated/EntityNode';
import { Button } from '@/components/ui/button';
import { Card, CardBody, CardHeader } from '@/components/ui/card';
import { EmptyState } from '@/components/ui/empty-state';
import { ErrorState } from '@/components/ui/error-state';
import { PageHeader } from '@/components/ui/page-header';
import { Skeleton } from '@/components/ui/skeleton';
import { StatusChip, type Tone } from '@/components/ui/status-chip';
import { cn } from '@/lib/cn';
import { formatBps } from '@/lib/format';
import { useCodeT } from '@/lib/i18n-helpers';
import { useStructure } from '@/project/use-project';
import { editorKey, StructureEditor, type EditorState } from './structure-editor';

const typeTone: Record<string, Tone> = { CHARGES: 'warning', PRODUITS: 'accent', MIXTE: 'positive' };

function EntityCard({
  node,
  canEdit,
  onEdit,
  onEditBu,
  onAddBu,
}: {
  node: EntityNode;
  canEdit: boolean;
  onEdit: () => void;
  onEditBu: (code: string) => void;
  onAddBu: () => void;
}) {
  const { t, tc } = useCodeT();
  const e = node.entity;
  const fields: [string, string][] = [
    [t('structure.fields.code'), e.code],
    [t('structure.fields.sector'), tc(`sectorsList.${e.sector}`)],
    [t('structure.fields.currency'), e.currency],
    [t('structure.fields.fyStart'), tc(`monthsList.${e.fyStartMonth}`)],
    [t('structure.fields.ownership'), formatBps(e.ownershipBps)],
    [t('editor.inScopeFrom'), e.inScopeFrom ?? '—'],
  ];
  return (
    <Card aria-labelledby="entity-card" data-testid="entity-card">
      <CardHeader
        titleId="entity-card"
        title={e.name}
        subtitle={t('structure.entityCard')}
        action={
          canEdit ? (
            <Button variant="secondary" size="sm" onClick={onEdit} data-testid="entity-edit">
              <Pencil aria-hidden="true" />
              {t('editor.editEntity')}
            </Button>
          ) : (
            <StatusChip tone={e.active ? 'positive' : 'neutral'}>{tc(`sectorsList.${e.sector}`)}</StatusChip>
          )
        }
      />
      <CardBody>
        <dl className="grid grid-cols-2 gap-x-6 gap-y-4 md:grid-cols-3">
          {fields.map(([k, v]) => (
            <div key={k} className="min-w-0">
              <dt className="caption-label text-text-3">{k}</dt>
              <dd className="mt-1 truncate text-body font-medium tabular">{v}</dd>
            </div>
          ))}
        </dl>
        <div className="mt-6 flex items-center justify-between gap-3">
          <h3 className="text-h3 font-semibold">{t('structure.fields.bus')}</h3>
          {canEdit ? (
            <Button variant="ghost" size="sm" onClick={onAddBu} data-testid="bu-add">
              <Plus aria-hidden="true" />
              {t('editor.addBu')}
            </Button>
          ) : null}
        </div>
        <div className="mt-2 overflow-x-auto">
          <table className="w-full min-w-[560px] text-body" data-testid="bu-table">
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
                {canEdit ? <th className="w-12" /> : null}
              </tr>
            </thead>
            <tbody>
              {node.bus.map((b) => (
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
                  <td className="text-text-2">{b.owner || '—'}</td>
                  {canEdit ? (
                    <td className="text-end">
                      <Button
                        variant="ghost"
                        size="icon"
                        aria-label={`${t('editor.editBu')} ${b.code}`}
                        onClick={() => onEditBu(b.code)}
                      >
                        <Pencil aria-hidden="true" />
                      </Button>
                    </td>
                  ) : null}
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </CardBody>
    </Card>
  );
}

/** Structure settings (EX-P01 to EX-P03), from the project file. */
export function StructurePage() {
  const { t } = useCodeT();
  const structure = useStructure();
  const [selected, setSelected] = useState<string | null>(null);
  const [editor, setEditor] = useState<EditorState | null>(null);
  const data = structure.data;
  const node = data?.entities.find((n) => n.entity.code === selected) ?? data?.entities[0];
  const canEdit = Boolean(data?.canEdit);

  return (
    <div className="mx-auto flex max-w-[1280px] flex-col gap-6">
      <PageHeader
        breadcrumb={[t('nav.groups.settings'), t('nav.structure')]}
        title={t('structure.title')}
        subtitle={t('structure.subtitle')}
        actions={
          canEdit ? (
            <Button onClick={() => setEditor({ kind: 'entity' })} data-testid="entity-add">
              <Plus aria-hidden="true" />
              {t('structure.addEntity')}
            </Button>
          ) : null
        }
      />
      {structure.isError ? <ErrorState onRetry={() => void structure.refetch()} /> : null}
      {!data && !structure.isError ? <Skeleton className="h-[480px] rounded-md" /> : null}
      {data && !canEdit ? (
        <p
          className="rounded-sm bg-surface-2 px-4 py-2.5 text-small text-text-2"
          data-testid="structure-readonly"
        >
          {t('editor.readOnly')}
        </p>
      ) : null}
      {data && data.entities.length === 0 ? (
        <div className="rounded-md border border-border bg-surface shadow-card">
          <EmptyState
            title={t('editor.emptyTitle')}
            body={t('editor.emptyBody')}
            action={
              canEdit ? (
                <Button onClick={() => setEditor({ kind: 'entity' })}>{t('editor.addEntity')}</Button>
              ) : null
            }
          />
        </div>
      ) : null}
      {data && node ? (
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
                  {data.holdingName}
                </div>
                <div role="group" className="ms-4 border-s border-border ps-2">
                  {data.entities.map((n) => (
                    <div key={n.entity.code}>
                      <button
                        type="button"
                        role="treeitem"
                        aria-selected={n.entity.code === node.entity.code}
                        aria-expanded="true"
                        onClick={() => setSelected(n.entity.code)}
                        className={cn(
                          'flex w-full items-center gap-2 rounded-sm px-2 py-1.5 text-start',
                          n.entity.code === node.entity.code
                            ? 'bg-accent-soft font-medium text-accent'
                            : 'hover:bg-surface-2',
                        )}
                      >
                        <Building2 className="size-4 shrink-0" aria-hidden="true" />
                        <span className="truncate">{n.entity.name}</span>
                        <span className="ms-auto text-caption text-text-3">{n.entity.code}</span>
                      </button>
                      <ul role="group" className="ms-5 border-s border-border ps-2">
                        {n.bus.map((b) => (
                          <li
                            key={b.code}
                            role="treeitem"
                            aria-selected="false"
                            className="flex items-center gap-2 px-2 py-1 text-small text-text-2"
                          >
                            <Building className="size-3.5 shrink-0 text-text-3" aria-hidden="true" />
                            <span className="truncate">{b.name}</span>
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
            <EntityCard
              node={node}
              canEdit={canEdit}
              onEdit={() => setEditor({ kind: 'entity', entity: node.entity })}
              onAddBu={() => setEditor({ kind: 'bu', entityCode: node.entity.code })}
              onEditBu={(code) => {
                const bu = node.bus.find((b) => b.code === code);
                if (bu) setEditor({ kind: 'bu', entityCode: node.entity.code, bu });
              }}
            />
            <p className="rounded-md border border-dashed border-border px-5 py-4 text-small text-text-2">
              {t('editor.axesSoon')}
            </p>
          </div>
        </div>
      ) : null}
      <StructureEditor
        key={editorKey(editor)}
        state={editor}
        onClose={() => setEditor(null)}
        onSaved={(code) => setSelected(code)}
      />
    </div>
  );
}
