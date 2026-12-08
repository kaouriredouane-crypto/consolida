import type { CgncFigure } from '@/backend/generated/CgncFigure';
import { Card, CardBody, CardHeader } from '@/components/ui/card';
import { useCodeT } from '@/lib/i18n-helpers';
import { FigureTable, type FigureTarget } from './figure-table';

/** État des soldes de gestion: TFR and CAF, N and N-1. */
export function EsgCard(props: {
  tfr: CgncFigure[];
  caf: CgncFigure[];
  subtitle: string;
  onDrill: (t: FigureTarget) => void;
}) {
  const { t } = useCodeT();
  return (
    <div className="grid grid-cols-1 gap-6 2xl:grid-cols-2" data-testid="cd-esg">
      <Card>
        <CardHeader title={t('cgncDashboard.esgCard.tfr')} subtitle={props.subtitle} />
        <CardBody>
          <FigureTable
            rows={props.tfr}
            prefix="cgncDashboard.esg"
            caption={t('cgncDashboard.esgCard.tfr')}
            testId="cd-tfr"
            onDrill={props.onDrill}
          />
        </CardBody>
      </Card>
      <Card>
        <CardHeader title={t('cgncDashboard.esgCard.caf')} subtitle={t('cgncDashboard.esgCard.cafNote')} />
        <CardBody>
          <FigureTable
            rows={props.caf}
            prefix="cgncDashboard.esg"
            caption={t('cgncDashboard.esgCard.caf')}
            testId="cd-caf"
          />
        </CardBody>
      </Card>
    </div>
  );
}
