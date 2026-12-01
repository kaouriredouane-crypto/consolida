import { Check, PencilLine } from 'lucide-react';
import type { Structure } from '@/backend/generated/Structure';
import { Button } from '@/components/ui/button';
import { Card, CardBody, CardHeader } from '@/components/ui/card';
import { cn } from '@/lib/cn';
import { useCodeT } from '@/lib/i18n-helpers';

/** BU × transverse axes matrix with bulk edit (EX-P04). */
export function AxesMatrix({ structure }: { structure: Structure }) {
  const { t, tc } = useCodeT();
  const rows = structure.entities.flatMap((e) => e.bus.map((b) => ({ ...b, entity: e })));
  return (
    <Card aria-labelledby="axes">
      <CardHeader
        titleId="axes"
        title={t('structure.axes')}
        subtitle={t('structure.axesHint')}
        action={
          <Button variant="secondary" size="sm">
            <PencilLine aria-hidden="true" />
            {t('structure.bulkEdit')}
          </Button>
        }
      />
      <CardBody>
        <div className="overflow-x-auto">
          <table className="w-full min-w-[720px] text-small" data-testid="axes-matrix">
            <thead>
              <tr className="text-text-3">
                <th
                  scope="col"
                  rowSpan={2}
                  className="caption-label border-b border-border py-2 text-start align-bottom"
                >
                  {t('common.bu')}
                </th>
                <th
                  scope="colgroup"
                  colSpan={structure.activities.length}
                  className="caption-label border-b border-border py-2 text-center"
                >
                  {t('structure.axisActivity')}
                </th>
                <th
                  scope="colgroup"
                  colSpan={structure.campuses.length}
                  className="caption-label border-b border-s border-border py-2 text-center"
                >
                  {t('structure.axisCampus')}
                </th>
              </tr>
              <tr className="text-text-2">
                {structure.activities.map((a) => (
                  <th
                    key={a}
                    scope="col"
                    className="border-b border-border px-2 py-2 text-center font-medium"
                  >
                    {tc(`structure.activities.${a}`)}
                  </th>
                ))}
                {structure.campuses.map((c, i) => (
                  <th
                    key={c}
                    scope="col"
                    className={cn(
                      'border-b border-border px-2 py-2 text-center font-medium',
                      i === 0 && 'border-s',
                    )}
                  >
                    {c}
                  </th>
                ))}
              </tr>
            </thead>
            <tbody>
              {rows.map((r) => (
                <tr
                  key={r.code}
                  className="h-[var(--row-height)] border-b border-border last:border-0 hover:bg-surface-2"
                >
                  <th scope="row" className="pe-3 text-start font-normal">
                    <span className="block font-medium text-text">{r.name}</span>
                    <span className="block text-caption text-text-3">{r.entity.shortName}</span>
                  </th>
                  {structure.activities.map((a) => (
                    <td key={a} className="text-center">
                      {r.activity === a ? (
                        <span className="inline-grid size-6 place-items-center rounded-full bg-accent text-accent-contrast">
                          <Check className="size-3.5" aria-label={tc(`structure.activities.${a}`)} />
                        </span>
                      ) : (
                        <span className="inline-block size-1.5 rounded-full bg-border" aria-hidden="true" />
                      )}
                    </td>
                  ))}
                  {structure.campuses.map((c, i) => (
                    <td key={c} className={cn('text-center', i === 0 && 'border-s border-border')}>
                      {r.entity.city === c ? (
                        <span className="inline-grid size-6 place-items-center rounded-full bg-accent-soft text-accent">
                          <Check className="size-3.5" aria-label={c} />
                        </span>
                      ) : (
                        <span className="inline-block size-1.5 rounded-full bg-border" aria-hidden="true" />
                      )}
                    </td>
                  ))}
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </CardBody>
    </Card>
  );
}
