import type { IfrsView } from '@/backend/generated/IfrsView';
import type { ImpairmentHypotheses } from '@/backend/generated/ImpairmentHypotheses';
import { Card, CardBody, CardHeader } from '@/components/ui/card';
import { useToasts } from '@/components/ui/toast';
import { errorMessage } from '@/lib/errors';
import { useCodeT } from '@/lib/i18n-helpers';
import { ImpairmentUnit } from './impairment-unit';
import { useIfrsSettingsSave } from './use-ifrs';

/** IAS 36 tests of the goodwill: one card per subsidiary (cash-generating unit). */
export function ImpairmentTab({ view, currency }: { view: IfrsView; currency: string }) {
  const { t } = useCodeT();
  const push = useToasts((s) => s.push);
  const save = useIfrsSettingsSave();
  const write = (entity: string, dcf: ImpairmentHypotheses | null) => {
    const impairment = Object.fromEntries(
      Object.entries(view.settings.impairment).filter(([e]) => e !== entity),
    );
    if (dcf) impairment[entity] = dcf;
    save.mutate(
      { ...view.settings, impairment },
      {
        onSuccess: () =>
          push({ text: t(dcf ? 'ifrs.toasts.impairmentSaved' : 'ifrs.toasts.impairmentReset', { entity }) }),
      },
    );
  };
  return (
    <div className="flex flex-col gap-6" data-testid="ifrs-impairment">
      <Card>
        <CardHeader
          title={t('ifrs.impairment.title')}
          subtitle={view.canEditSettings ? t('ifrs.impairment.subtitle') : t('ifrs.impairment.readOnly')}
        />
        {view.impairments.length === 0 || save.isError ? (
          <CardBody>
            {view.impairments.length === 0 ? (
              <p className="text-small text-text-2" data-testid="ifrs-imp-empty">
                {t('ifrs.impairment.empty')}
              </p>
            ) : null}
            {save.isError ? (
              <p className="text-small text-negative" data-testid="ifrs-imp-error">
                {errorMessage(t, save.error)}
              </p>
            ) : null}
          </CardBody>
        ) : null}
      </Card>
      {view.impairments.map((u) => (
        <ImpairmentUnit
          key={`${u.entity}-${JSON.stringify(u.dcf)}`}
          test={u}
          currency={currency}
          canEdit={view.canEditSettings}
          pending={save.isPending}
          onSave={(d) => write(u.entity, d)}
          onReset={() => write(u.entity, null)}
        />
      ))}
    </div>
  );
}
