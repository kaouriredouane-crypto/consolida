import { useMutation, useQueryClient } from '@tanstack/react-query';
import { useMemo, useState } from 'react';
import type { Axis } from '@/backend/generated/Axis';
import type { SettingRecord } from '@/backend/generated/SettingRecord';
import type { StructureView } from '@/backend/generated/StructureView';
import { Button } from '@/components/ui/button';
import { Card, CardBody, CardHeader } from '@/components/ui/card';
import { Select } from '@/components/ui/field';
import { useToasts } from '@/components/ui/toast';
import { errorMessage } from '@/lib/errors';
import { useCodeT } from '@/lib/i18n-helpers';
import { rpc } from '@/project/use-project';
import { SETTINGS_KEY } from './use-settings';

type Matrix = Record<string, Record<string, string>>;

const fromAxes = (axes: Axis[]): Matrix =>
  Object.fromEntries(axes.map((a) => [a.code, { ...a.assignments }]));

/**
 * BU × axes matrix (EX-P04): one value per BU and axis, edited cell by
 * cell or in bulk on the selected rows, then saved axis by axis.
 */
export function AxesMatrix({
  axes,
  structure,
  canEdit,
}: {
  axes: Axis[];
  structure: StructureView;
  canEdit: boolean;
}) {
  const { t } = useCodeT();
  const client = useQueryClient();
  const push = useToasts((s) => s.push);
  const initial = useMemo(() => fromAxes(axes), [axes]);
  const [matrix, setMatrix] = useState<Matrix>(initial);
  const [selected, setSelected] = useState<Set<string>>(new Set());
  const [bulkAxis, setBulkAxis] = useState(axes[0]?.code ?? '');
  const [bulkValue, setBulkValue] = useState('');
  const bus = structure.entities.flatMap((n) => n.bus.map((b) => ({ ...b, entityName: n.entity.name })));
  const changed = axes.filter(
    (a) => JSON.stringify(matrix[a.code] ?? {}) !== JSON.stringify(initial[a.code] ?? {}),
  );

  const setCell = (axis: string, bu: string, value: string) =>
    setMatrix((m) => {
      const row = Object.fromEntries(Object.entries(m[axis] ?? {}).filter(([k]) => k !== bu));
      if (value) row[bu] = value;
      return { ...m, [axis]: row };
    });
  const save = useMutation({
    mutationFn: async () => {
      for (const a of changed) {
        const record: SettingRecord = { kind: 'AXIS', data: { ...a, assignments: matrix[a.code] ?? {} } };
        await rpc<SettingRecord>({ cmd: 'saveSetting', args: record });
      }
    },
    onSuccess: () => {
      void client.invalidateQueries({ queryKey: SETTINGS_KEY });
      push({ text: t('settings.saved') });
    },
  });
  const bulk = axes.find((a) => a.code === bulkAxis);

  return (
    <Card aria-labelledby="axes-matrix">
      <CardHeader
        titleId="axes-matrix"
        title={t('settings.axes.matrix')}
        subtitle={t('settings.axes.matrixHint')}
      />
      <CardBody className="flex flex-col gap-4">
        {canEdit ? (
          <div
            className="flex flex-wrap items-center gap-2 rounded-sm bg-surface-2 p-3"
            data-testid="axes-bulk"
          >
            <span className="text-small text-text-2">
              {t('settings.axes.bulk', { count: selected.size })}
            </span>
            <Select
              aria-label={t('settings.axes.axis')}
              className="w-auto"
              value={bulkAxis}
              onChange={(e) => setBulkAxis(e.target.value)}
            >
              {axes.map((a) => (
                <option key={a.code} value={a.code}>
                  {a.name}
                </option>
              ))}
            </Select>
            <Select
              aria-label={t('settings.axes.value')}
              className="w-auto"
              value={bulkValue}
              onChange={(e) => setBulkValue(e.target.value)}
              data-testid="axes-bulk-value"
            >
              <option value="">{t('settings.axes.noValue')}</option>
              {bulk?.values.map((v) => (
                <option key={v.code} value={v.code}>
                  {v.label}
                </option>
              ))}
            </Select>
            <Button
              variant="secondary"
              size="sm"
              disabled={selected.size === 0 || !bulk}
              onClick={() => selected.forEach((bu) => setCell(bulkAxis, bu, bulkValue))}
              data-testid="axes-bulk-apply"
            >
              {t('settings.axes.apply')}
            </Button>
          </div>
        ) : null}
        <div tabIndex={0} className="scroll-region overflow-x-auto">
          <table
            className="w-full text-body"
            style={{ minWidth: 360 + axes.length * 180 }}
            data-testid="axes-matrix-table"
          >
            <thead>
              <tr className="border-b border-border text-text-3">
                {canEdit ? (
                  <th className="w-10">
                    <input
                      type="checkbox"
                      aria-label={t('settings.axes.selectAll')}
                      className="size-4 accent-[var(--accent)]"
                      checked={selected.size === bus.length && bus.length > 0}
                      onChange={(e) => setSelected(new Set(e.target.checked ? bus.map((b) => b.code) : []))}
                    />
                  </th>
                ) : null}
                <th scope="col" className="caption-label py-2 text-start">
                  {t('common.bu')}
                </th>
                {axes.map((a) => (
                  <th key={a.code} scope="col" className="caption-label px-2 py-2 text-start">
                    {a.name}
                  </th>
                ))}
              </tr>
            </thead>
            <tbody>
              {bus.map((b) => (
                <tr key={b.code} className="h-[var(--row-height)] border-b border-border last:border-0">
                  {canEdit ? (
                    <td>
                      <input
                        type="checkbox"
                        aria-label={`${t('settings.axes.select')} ${b.code}`}
                        className="size-4 accent-[var(--accent)]"
                        checked={selected.has(b.code)}
                        onChange={(e) =>
                          setSelected((s) => {
                            const next = new Set(s);
                            if (e.target.checked) next.add(b.code);
                            else next.delete(b.code);
                            return next;
                          })
                        }
                      />
                    </td>
                  ) : null}
                  <th scope="row" className="text-start font-medium">
                    {b.name}{' '}
                    <span className="text-caption font-normal text-text-3">
                      {b.code} · {b.entityName}
                    </span>
                  </th>
                  {axes.map((a) => {
                    const value = matrix[a.code]?.[b.code] ?? '';
                    return (
                      <td key={a.code} className="px-2">
                        {canEdit ? (
                          <Select
                            aria-label={`${a.name} ${b.code}`}
                            className="h-8"
                            value={value}
                            onChange={(e) => setCell(a.code, b.code, e.target.value)}
                          >
                            <option value="">—</option>
                            {a.values.map((v) => (
                              <option key={v.code} value={v.code}>
                                {v.label}
                              </option>
                            ))}
                          </Select>
                        ) : (
                          <span className="text-text-2">
                            {a.values.find((v) => v.code === value)?.label ?? '—'}
                          </span>
                        )}
                      </td>
                    );
                  })}
                </tr>
              ))}
            </tbody>
          </table>
        </div>
        {save.error ? (
          <p role="alert" className="text-small text-negative">
            {errorMessage(t, save.error)}
          </p>
        ) : null}
        {canEdit ? (
          <div className="flex items-center justify-end gap-3">
            {changed.length ? (
              <span className="text-small text-text-2">{t('settings.axes.unsaved')}</span>
            ) : null}
            <Button variant="ghost" disabled={!changed.length} onClick={() => setMatrix(initial)}>
              {t('settings.cancel')}
            </Button>
            <Button
              disabled={!changed.length || save.isPending}
              onClick={() => save.mutate()}
              data-testid="axes-matrix-save"
            >
              {t('settings.axes.saveMatrix')}
            </Button>
          </div>
        ) : null}
      </CardBody>
    </Card>
  );
}
