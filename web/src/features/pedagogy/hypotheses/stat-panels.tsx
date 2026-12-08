import type { StatModel } from '@/backend/generated/StatModel';
import { CurriculaEditor } from './curricula-editor';
import { STAT_FIELDS } from './param-fields';
import { ParamsEditor } from './params-editor';
import { ProgramsEditor } from './programs-editor';
import { RatesEditor } from './rates-editor';
import { ScenariosEditor } from './scenarios-editor';
import { StatCohortsEditor } from './stat-cohorts-editor';

export type StatTab = 'programs' | 'params' | 'scenarios' | 'headcounts' | 'curricula' | 'rates';

interface Props {
  tab: StatTab;
  model: StatModel;
  disabled: boolean;
  onChange: (model: StatModel) => void;
}

/** Editors of the statistical method. */
export function StatPanels({ tab, model: s, disabled, onChange }: Props) {
  switch (tab) {
    case 'params':
      return <ParamsEditor model={s} fields={STAT_FIELDS} disabled={disabled} onChange={onChange} />;
    case 'scenarios':
      return <ScenariosEditor model={s} disabled={disabled} onChange={onChange} />;
    case 'programs':
      return <ProgramsEditor model={s} disabled={disabled} onChange={onChange} />;
    case 'headcounts':
      return <StatCohortsEditor model={s} disabled={disabled} onChange={onChange} />;
    case 'curricula':
      return <CurriculaEditor model={s} disabled={disabled} onChange={onChange} />;
    case 'rates':
      return (
        <RatesEditor
          rows={s.rates}
          programs={s.programs}
          disabled={disabled}
          onChange={(rates) => onChange({ ...s, rates })}
        />
      );
  }
}
